#!/usr/bin/env python3
"""Deploy a verified BAR using the documented BlackCurrant App World publishing API."""

import argparse
import json
import os
from pathlib import Path
import re
import time
from urllib.error import HTTPError, URLError
from urllib.parse import urljoin, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener
from zipfile import ZipFile

from launch_assets import PACKAGE


ORIGIN = 'https://appworld.blackcurrant.cloud'


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


class AppWorld:
    def __init__(self, token):
        self.token = token
        self.opener = build_opener(NoRedirect())

    def request(self, method, url, *, authorized=True, headers=None, data=None, decode=True):
        target = urlsplit(url)
        if target.scheme != 'https' or not target.netloc or target.username or target.password:
            raise ValueError('App World supplied an invalid HTTPS URL')
        if authorized and target.netloc != urlsplit(ORIGIN).netloc:
            raise ValueError('App World supplied an off-origin URL for an authenticated request')
        headers = dict(headers or {})
        if authorized:
            headers['Authorization'] = f'Bearer {self.token}'
        try:
            request = Request(url, method=method, headers=headers, data=data)
            with self.opener.open(request, timeout=60) as response:
                return json.load(response) if decode else None
        except HTTPError as error:
            raise RuntimeError(f'App World {method} returned HTTP {error.code}') from None
        except TimeoutError:
            raise RuntimeError(f'App World {method} timed out') from None
        except URLError as error:
            reason = type(error.reason).__name__
            raise RuntimeError(f'App World {method} could not connect ({reason})') from None


def deploy(api, listing, bar, mode):
    if not re.fullmatch(r'[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}', listing):
        raise ValueError('BB_WORLD_LISTING_ID must identify an App World listing')
    with ZipFile(bar) as archive:
        manifest = archive.read('META-INF/MANIFEST.MF').decode().splitlines()
    if f'Package-Name: {PACKAGE}' not in manifest:
        raise ValueError(f'BAR does not belong to {PACKAGE}')

    print('Checking the App World publish token and listing', flush=True)
    identity = api.request('GET', f'{ORIGIN}/api/ci/listing')['listing']
    if identity.get('id') != listing or identity.get('packageIdentity') != PACKAGE:
        raise ValueError('App World token does not match the configured Tile Foundry listing')

    endpoint = f'{ORIGIN}/api/ci/listings/{listing}/publishes'
    size = bar.stat().st_size
    print('Reserving the App World upload', flush=True)
    reserved = api.request('POST', endpoint, headers={'Content-Type': 'application/json'},
                           data=json.dumps({'sizeBytes': size, 'mode': mode}).encode())
    publish_id = reserved.get('publishId', '')
    if not re.fullmatch(r'[a-zA-Z0-9_-]+', publish_id):
        raise ValueError('App World did not return a valid publish ID')
    upload_mode = reserved.get('uploadMode')
    upload_url = reserved.get('uploadUrl')
    if upload_mode not in ('presigned', 'proxy') or not isinstance(upload_url, str) or not upload_url:
        raise ValueError('App World did not return a supported upload destination')
    if upload_mode == 'proxy':
        upload_url = urljoin(ORIGIN, upload_url)
    print(f'App World publish {publish_id} ({mode})', flush=True)
    with bar.open('rb') as binary:
        api.request('PUT', upload_url, authorized=upload_mode == 'proxy', decode=False,
                    headers={'Content-Type': 'application/vnd.rim.cod', 'Content-Length': str(size)},
                    data=binary)
    status_url = f'{endpoint}/{publish_id}'
    api.request('POST', f'{status_url}/complete', decode=False)
    for attempt in range(60):
        record = api.request('GET', status_url)['publish']
        state = record['status']
        if state in ('stored', 'released', 'failed', 'expired'):
            if record.get('error') or state != ('released' if mode == 'release' else 'stored'):
                raise RuntimeError(f'App World publish {publish_id} ended as {state}; inspect publish history')
            print(f'App World publish {publish_id}: {state}', flush=True)
            return
        if attempt < 59:
            time.sleep(10)
    raise RuntimeError(f'Timed out waiting for App World publish {publish_id}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bar', type=Path)
    parser.add_argument('mode', choices=('upload', 'release'))
    args = parser.parse_args()
    token = os.environ.get('BB_WORLD_TOKEN')
    if not token:
        raise SystemExit('Missing BB_WORLD_TOKEN in the GitHub Actions prod environment')
    try:
        deploy(AppWorld(token), os.environ.get('BB_WORLD_LISTING_ID', ''), args.bar, args.mode)
    except (OSError, ValueError, KeyError, TypeError, RuntimeError) as error:
        raise SystemExit(str(error) if isinstance(error, (ValueError, RuntimeError)) else 'App World publish could not complete') from None
