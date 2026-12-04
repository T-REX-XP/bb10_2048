use bb10_sdl::{DOUBLEBUF, HWSURFACE, INIT_VIDEO};
use bbui_core::canvas::Canvas;
use tile_foundry::game::Game;
use tile_foundry::view::{Action, Layout};

const ACTIVE: u8 = 1;
const DOWN: u8 = 5;
const UP: u8 = 6;
const QUIT: u8 = 12;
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
    fn SDL_Flip(surface: *mut Surface) -> i32;
    fn SDL_LockSurface(surface: *mut Surface) -> i32;
    fn SDL_UnlockSurface(surface: *mut Surface);
    fn SDL_PollEvent(event: *mut u8) -> i32;
    fn SDL_GetError() -> *const u8;
    fn SDL_Quit();
    fn setenv(name: *const u8, value: *const u8, overwrite: i32) -> i32;
    fn time(result: *mut i32) -> i32;
    fn usleep(microseconds: u32) -> i32;
    fn write(fd: i32, bytes: *const u8, len: usize) -> isize;
    fn exit(code: i32) -> !;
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
            play(surface)
        };
        SDL_Quit();
        result
    }
}

unsafe fn play(surface: *mut Surface) -> i32 {
    let layout = Layout::new((*surface).width, (*surface).height);
    let mut game = Game::new(time(core::ptr::null_mut()) as u64);
    let mut dirty = true;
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
                DOWN if button == LEFT_BUTTON && pressed.is_none() => {
                    pressed = Some((which, point))
                }
                UP if button == LEFT_BUTTON => {
                    if let Some((contact, start)) = pressed {
                        if contact == which {
                            pressed = None;
                            match layout.gesture(start, point) {
                                Some(Action::Move(direction)) => dirty |= game.slide(direction),
                                Some(Action::Restart) => {
                                    game.restart();
                                    dirty = true;
                                }
                                None => {}
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if dirty {
            if !draw(surface, &layout, &game) {
                report_sdl_error();
                return 1;
            }
            dirty = false;
        }
        usleep(16_000);
    }
}

unsafe fn draw(surface: *mut Surface, layout: &Layout, game: &Game) -> bool {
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
            game,
        );
    }
    SDL_UnlockSurface(surface);
    valid && SDL_Flip(surface) == 0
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
