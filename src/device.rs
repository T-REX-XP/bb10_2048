use bb10_sdl::{DOUBLEBUF, HWSURFACE, INIT_VIDEO};
use bbui_core::canvas::Canvas;
use tile_foundry::app::{Action, App, Menu, Page, Preferences};
use tile_foundry::view::Layout;

const ACTIVE: u8 = 1;
const DOWN: u8 = 5;
const UP: u8 = 6;
const QUIT: u8 = 12;
const USER_EVENT: u8 = 24;
const LEFT_BUTTON: u8 = 1;

// SDL_Surface prefix for the 32-bit SDL 1.2 ABI. SDL owns the pixels.
#[repr(C)]
struct Surface {
    flags: u32,
    format: *mut u8,
    width: i32,
    height: i32,
    pitch: u16,
    pixels: *mut u32,
}

#[repr(align(4))]
struct Event([u8; 56]);

extern "C" {
    fn SDL_Init(flags: u32) -> i32;
    fn SDL_SetVideoMode(w: i32, h: i32, bpp: i32, flags: u32) -> *mut Surface;
    fn SDL_ShowCursor(toggle: i32) -> i32;
    fn SDL_Flip(surface: *mut Surface) -> i32;
    fn SDL_LockSurface(surface: *mut Surface) -> i32;
    fn SDL_UnlockSurface(surface: *mut Surface);
    fn SDL_PollEvent(event: *mut u8) -> i32;
    fn SDL_GetError() -> *const u8;
    fn SDL_GetTicks() -> u32;
    fn SDL_Quit();
    fn setenv(name: *const u8, value: *const u8, overwrite: i32) -> i32;
    fn time(result: *mut i32) -> i32;
    fn usleep(microseconds: u32) -> i32;
    fn write(fd: i32, bytes: *const u8, len: usize) -> isize;
    fn exit(code: i32) -> !;
    fn fopen(
        path: *const core::ffi::c_char,
        mode: *const core::ffi::c_char,
    ) -> *mut core::ffi::c_void;
    fn fread(buffer: *mut u8, size: usize, count: usize, stream: *mut core::ffi::c_void) -> usize;
    fn fwrite(
        buffer: *const u8,
        size: usize,
        count: usize,
        stream: *mut core::ffi::c_void,
    ) -> usize;
    fn fclose(stream: *mut core::ffi::c_void) -> i32;
    fn rename(from: *const core::ffi::c_char, to: *const core::ffi::c_char) -> i32;
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    // SAFETY: this is the only thread that calls SDL and it owns the video lifecycle.
    unsafe {
        setenv(
            c"SDL_VIDEODRIVER".as_ptr().cast(),
            c"playbook".as_ptr().cast(),
            1,
        );
        setenv(
            c"SCREEN_IDLE_NORMAL".as_ptr().cast(),
            c"1".as_ptr().cast(),
            1,
        );
        if SDL_Init(INIT_VIDEO) != 0 {
            report_sdl_error();
            return 1;
        }
        // Zero dimensions select the current display resolution in SDL 1.2.
        let surface = SDL_SetVideoMode(0, 0, 32, HWSURFACE | DOUBLEBUF);
        let result = if surface.is_null() || (*surface).width < 240 || (*surface).height < 240 {
            report_sdl_error();
            1
        } else {
            // Touch is delivered as mouse events, but the game needs no pointer glyph.
            SDL_ShowCursor(0);
            play(surface)
        };
        SDL_Quit();
        result
    }
}

unsafe fn play(surface: *mut Surface) -> i32 {
    let layout = Layout::new((*surface).width, (*surface).height);
    let mut app = App::new(time(core::ptr::null_mut()) as u64, read_preferences());
    let mut dirty = true;
    let mut previous_frame_animated = false;
    let mut pressed = None;
    let mut event = Event([0; 56]);

    loop {
        while SDL_PollEvent(event.0.as_mut_ptr()) > 0 {
            let [kind, which, button, _, x0, x1, y0, y1, ..] = event.0;
            let point = (
                i16::from_ne_bytes([x0, x1]) as i32,
                i16::from_ne_bytes([y0, y1]) as i32,
            );
            match kind {
                QUIT => return 0,
                ACTIVE => {
                    pressed = None;
                    dirty |= which != 0;
                }
                // The pinned SDL PlayBook driver posts user event code 0 on NAVIGATOR_SWIPE_DOWN.
                USER_EVENT if [x0, x1, y0, y1] == [0; 4] && app.page == Page::Game => {
                    pressed = None;
                    if app.menu != Some(Menu::Top) {
                        app.dispatch(Action::OpenMenu(Menu::Top), SDL_GetTicks());
                        dirty = true;
                    }
                }
                DOWN if button == LEFT_BUTTON && pressed.is_none() => {
                    pressed = Some((which, point))
                }
                UP if button == LEFT_BUTTON => {
                    if let Some((contact, start)) = pressed {
                        if contact == which {
                            pressed = None;
                            if let Some(action) = layout.gesture(&app, start, point) {
                                let old = app.preferences;
                                app.dispatch(action, SDL_GetTicks());
                                if app.preferences != old {
                                    app.save_failed = !save_preferences(app.preferences);
                                }
                                dirty = true;
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        let now = SDL_GetTicks();
        let animated = app.animation(now).is_some();
        if dirty || animated || previous_frame_animated {
            if !draw(surface, &layout, &app, now) {
                report_sdl_error();
                return 1;
            }
            dirty = false;
        }
        previous_frame_animated = animated;
        usleep(16_000);
    }
}

unsafe fn draw(surface: *mut Surface, layout: &Layout, app: &App, now: u32) -> bool {
    if SDL_LockSurface(surface) != 0 {
        return false;
    }
    // Pixel pointers can change when a driver flips buffers. Borrow them only while locked.
    let stride = usize::from((*surface).pitch) / 4;
    let width = (*surface).width as usize;
    let height = (*surface).height as usize;
    let pixels = (*surface).pixels;
    let valid = !pixels.is_null() && stride >= width;
    if valid {
        let px = core::slice::from_raw_parts_mut(pixels, stride * height);
        layout.draw(
            &mut Canvas {
                w: width,
                h: height,
                stride,
                px,
            },
            app,
            now,
        );
    }
    SDL_UnlockSurface(surface);
    valid && SDL_Flip(surface) == 0
}

unsafe fn read_preferences() -> Preferences {
    // Navigator starts the binary in its application sandbox, where data/ is writable.
    let file = fopen(c"data/tile-foundry.settings".as_ptr(), c"rb".as_ptr());
    if file.is_null() {
        return Preferences::default();
    }
    let mut bytes = [0; Preferences::ENCODED_LEN + 1];
    let length = fread(bytes.as_mut_ptr(), 1, bytes.len(), file);
    fclose(file);
    Preferences::decode(&bytes[..length])
}

unsafe fn save_preferences(preferences: Preferences) -> bool {
    let temporary = c"data/tile-foundry.settings.tmp";
    let file = fopen(temporary.as_ptr(), c"wb".as_ptr());
    if file.is_null() {
        return false;
    }
    let bytes = preferences.encode();
    let complete = fwrite(bytes.as_ptr(), 1, bytes.len(), file) == bytes.len();
    let closed = fclose(file) == 0;
    complete && closed && rename(temporary.as_ptr(), c"data/tile-foundry.settings".as_ptr()) == 0
}

unsafe fn report_sdl_error() {
    let error = SDL_GetError();
    if !error.is_null() {
        let mut length = 0;
        while length < 512 && *error.add(length) != 0 {
            length += 1;
        }
        write(2, error, length);
        write(2, b"\n".as_ptr(), 1);
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    unsafe { exit(1) }
}
