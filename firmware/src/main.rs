use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::prelude::*;
use esp_idf_hal::uart::{UartConfig, UartDriver};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306, mode::BufferedGraphicsMode};
use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
    primitives::{Rectangle, PrimitiveStyle},
};
use qrcode::{QrCode, EcLevel};

mod wallet;
mod stellar;
mod commands;
mod storage;
mod display;

const PIN_LENGTH: usize = 4;
// default PIN: C-C-R-R (confirm, confirm, reject, reject)
const DEFAULT_PIN: [bool; 4] = [true, true, false, false];

use wallet::Wallet;
use commands::{Command, Response};

fn main() {
    esp_idf_sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let p = Peripherals::take().unwrap();

    let uart = UartDriver::new(
        p.uart0,
        p.pins.gpio1,
        p.pins.gpio3,
        Option::<esp_idf_hal::gpio::Gpio0>::None,
        Option::<esp_idf_hal::gpio::Gpio0>::None,
        &UartConfig::default().baudrate(Hertz(115200)),
    ).expect("uart fucked");

    let i2c = I2cDriver::new(
        p.i2c0,
        p.pins.gpio32,
        p.pins.gpio33,
        &I2cConfig::new().baudrate(400.kHz().into()),
    ).expect("i2c fucked");

    let interface = I2CDisplayInterface::new(i2c);
    let mut disp = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    disp.init().ok();

    let mut btn_confirm = PinDriver::input(p.pins.gpio25).unwrap();
    let mut btn_reject = PinDriver::input(p.pins.gpio12).unwrap();
    btn_confirm.set_pull(Pull::Up).unwrap();
    btn_reject.set_pull(Pull::Up).unwrap();

    let wallet = Wallet::load_or_create();
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    // epic boot animation
    boot_animation(&mut disp);

    // require PIN to unlock
    enter_pin(&mut disp, &mut btn_confirm, &mut btn_reject);

    // show ready screen
    disp.clear(BinaryColor::Off).ok();
    Text::new("WALLET READY", Point::new(0, 10), style).draw(&mut disp).ok();
    Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(&mut disp).ok();
    disp.flush().ok();

    let mut buf = [0u8; 2048];
    let mut buf_idx = 0;

    loop {
        let mut byte = [0u8; 1];
        if uart.read(&mut byte, 0).unwrap_or(0) > 0 {
            if byte[0] == b'\n' || byte[0] == b'\r' {
                if buf_idx > 0 {
                    if let Ok(cmd_str) = core::str::from_utf8(&buf[..buf_idx]) {
                        let cmd_str = cmd_str.trim();
                        let resp = handle_cmd(cmd_str, &wallet, &mut disp, &mut btn_confirm, &mut btn_reject);
                        let resp_json = serde_json::to_string(&resp).unwrap_or("{}".into());
                        uart.write(resp_json.as_bytes()).ok();
                        uart.write(b"\n").ok();
                    }
                    buf_idx = 0;
                }
            } else if buf_idx < buf.len() {
                buf[buf_idx] = byte[0];
                buf_idx += 1;
            }
        }
        FreeRtos::delay_ms(5);
    }
}

type Display = Ssd1306<I2CInterface<I2cDriver<'static>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>;

// epic boot animation
fn boot_animation(disp: &mut Display) {
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    // frame 1: empty
    disp.clear(BinaryColor::Off).ok();
    disp.flush().ok();
    FreeRtos::delay_ms(200);

    // frame 2-5: draw wallet icon building up
    for frame in 0..5 {
        disp.clear(BinaryColor::Off).ok();

        // draw shield/wallet shape
        let cx = 64;
        let cy = 25;

        if frame >= 1 {
            // top of shield
            for x in (cx-15)..=(cx+15) {
                Rectangle::new(Point::new(x, cy-15), Size::new(1, 2))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(disp).ok();
            }
        }
        if frame >= 2 {
            // sides
            for y in (cy-15)..=(cy+10) {
                Rectangle::new(Point::new(cx-15, y), Size::new(2, 1))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(disp).ok();
                Rectangle::new(Point::new(cx+14, y), Size::new(2, 1))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(disp).ok();
            }
        }
        if frame >= 3 {
            // bottom point
            for i in 0..15 {
                Rectangle::new(Point::new(cx-15+i, cy+10+i), Size::new(2, 1))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(disp).ok();
                Rectangle::new(Point::new(cx+14-i, cy+10+i), Size::new(2, 1))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(disp).ok();
            }
        }
        if frame >= 4 {
            // star/key inside
            Text::new("*", Point::new(cx-3, cy+5), style).draw(disp).ok();
        }

        disp.flush().ok();
        FreeRtos::delay_ms(150);
    }

    // text animation
    FreeRtos::delay_ms(200);
    disp.clear(BinaryColor::Off).ok();
    Text::new("STELLAR", Point::new(32, 20), style).draw(disp).ok();
    disp.flush().ok();
    FreeRtos::delay_ms(300);

    Text::new("HARDWARE", Point::new(28, 35), style).draw(disp).ok();
    disp.flush().ok();
    FreeRtos::delay_ms(300);

    Text::new("WALLET", Point::new(36, 50), style).draw(disp).ok();
    disp.flush().ok();
    FreeRtos::delay_ms(500);

    // flash effect
    disp.clear(BinaryColor::On).ok();
    disp.flush().ok();
    FreeRtos::delay_ms(50);
    disp.clear(BinaryColor::Off).ok();
    disp.flush().ok();
    FreeRtos::delay_ms(100);
}

// PIN entry - returns true if correct
fn enter_pin<C, R>(disp: &mut Display, btn_confirm: &mut C, btn_reject: &mut R) -> bool
where
    C: embedded_hal::digital::InputPin,
    R: embedded_hal::digital::InputPin,
{
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let mut entered: [bool; PIN_LENGTH] = [false; PIN_LENGTH];
    let mut idx = 0;

    loop {
        disp.clear(BinaryColor::Off).ok();
        Text::new("ENTER PIN", Point::new(30, 15), style).draw(disp).ok();

        // show entered digits as dots/pattern
        let mut pin_display = String::new();
        for i in 0..PIN_LENGTH {
            if i < idx {
                pin_display.push_str(if entered[i] { "O " } else { "X " });
            } else {
                pin_display.push_str("_ ");
            }
        }
        Text::new(&pin_display, Point::new(40, 35), style).draw(disp).ok();
        Text::new("[OK]=O  [NO]=X", Point::new(15, 55), style).draw(disp).ok();
        disp.flush().ok();

        // wait for button
        loop {
            if btn_confirm.is_low().unwrap_or(false) {
                entered[idx] = true;
                idx += 1;
                FreeRtos::delay_ms(200); // debounce
                break;
            }
            if btn_reject.is_low().unwrap_or(false) {
                entered[idx] = false;
                idx += 1;
                FreeRtos::delay_ms(200);
                break;
            }
            FreeRtos::delay_ms(10);
        }

        if idx >= PIN_LENGTH {
            // check PIN
            if entered == DEFAULT_PIN {
                disp.clear(BinaryColor::Off).ok();
                Text::new("UNLOCKED!", Point::new(30, 30), style).draw(disp).ok();
                disp.flush().ok();
                FreeRtos::delay_ms(800);
                return true;
            } else {
                disp.clear(BinaryColor::Off).ok();
                Text::new("WRONG PIN!", Point::new(25, 25), style).draw(disp).ok();
                Text::new("TRY AGAIN", Point::new(30, 40), style).draw(disp).ok();
                disp.flush().ok();
                FreeRtos::delay_ms(1000);
                idx = 0; // reset
            }
        }
    }
}

// draw QR code on display - inverted for proper scanning (black on white)
fn draw_qr(disp: &mut Display, data: &str) {
    // fill screen white first
    disp.clear(BinaryColor::On).ok();

    if let Ok(code) = QrCode::with_error_correction_level(data, EcLevel::L) {
        let modules = code.to_colors();
        let size = code.width();
        let scale = if size > 32 { 1 } else { 64 / size }; // smaller scale for dense QR
        let qr_size = size * scale;
        let offset_x = (128 - qr_size) / 2;
        let offset_y = (64 - qr_size) / 2;

        for (i, color) in modules.iter().enumerate() {
            let x = (i % size) * scale + offset_x;
            let y = (i / size) * scale + offset_y;
            if *color == qrcode::Color::Dark {
                // draw BLACK pixels on white background
                Rectangle::new(
                    Point::new(x as i32, y as i32),
                    Size::new(scale as u32, scale as u32)
                )
                .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
                .draw(disp).ok();
            }
        }
    }
    disp.flush().ok();
}

// animated loading spinner - call multiple times in loop
fn draw_spinner(disp: &mut Display, frame: u8, msg: &str) {
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    disp.clear(BinaryColor::Off).ok();

    // spinner chars: ◐◓◑◒ but we'll use simple rotation
    let spinner_chars = ["|", "/", "-", "\\"];
    let spinner = spinner_chars[(frame % 4) as usize];

    Text::new(spinner, Point::new(60, 30), style).draw(disp).ok();
    Text::new(msg, Point::new(20, 50), style).draw(disp).ok();
    disp.flush().ok();
}

// checkmark animation for success
fn draw_checkmark(disp: &mut Display) {
    disp.clear(BinaryColor::Off).ok();
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    // animate checkmark appearing
    for i in 0..3 {
        if i >= 1 {
            // first part of check (down stroke)
            for t in 0..10 {
                let x = 44 + t;
                let y = 32 + t;
                Rectangle::new(Point::new(x, y), Size::new(2, 2))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(disp).ok();
            }
        }
        if i >= 2 {
            // second part of check (up stroke)
            for t in 0..30 {
                let x = 54 + t;
                let y = 42 - t;
                Rectangle::new(Point::new(x, y), Size::new(2, 2))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(disp).ok();
            }
        }
        disp.flush().ok();
        FreeRtos::delay_ms(150);
    }

    Text::new("SUCCESS!", Point::new(32, 58), style).draw(disp).ok();
    disp.flush().ok();
}

// X animation for rejection
fn draw_rejection(disp: &mut Display) {
    disp.clear(BinaryColor::Off).ok();
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    // draw X
    for t in 0..20 {
        // diagonal 1
        Rectangle::new(Point::new(54 + t, 20 + t), Size::new(2, 2))
            .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
            .draw(disp).ok();
        // diagonal 2
        Rectangle::new(Point::new(74 - t, 20 + t), Size::new(2, 2))
            .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
            .draw(disp).ok();
    }

    Text::new("REJECTED", Point::new(32, 55), style).draw(disp).ok();
    disp.flush().ok();
}

fn handle_cmd<C, R>(
    cmd_str: &str,
    wallet: &Wallet,
    disp: &mut Display,
    btn_confirm: &mut C,
    btn_reject: &mut R,
) -> Response
where
    C: embedded_hal::digital::InputPin,
    R: embedded_hal::digital::InputPin,
{
    let cmd: Command = match serde_json::from_str(cmd_str) {
        Ok(c) => c,
        Err(_) => return Response::error("json parse failed"),
    };

    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    match cmd {
        Command::Ping => {
            disp.clear(BinaryColor::Off).ok();
            Text::new("CONNECTED", Point::new(0, 10), style).draw(disp).ok();
            Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
            disp.flush().ok();
            Response::pong()
        }

        Command::GetPublicKey => {
            disp.clear(BinaryColor::Off).ok();
            Text::new("WALLET READY", Point::new(0, 10), style).draw(disp).ok();
            Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
            disp.flush().ok();
            Response::public_key(&wallet.get_public_key())
        }

        Command::ShowQr => {
            draw_qr(disp, &wallet.get_public_key());
            FreeRtos::delay_ms(5000); // show for 5 seconds

            // back to ready screen
            disp.clear(BinaryColor::Off).ok();
            Text::new("WALLET READY", Point::new(0, 10), style).draw(disp).ok();
            Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
            disp.flush().ok();
            Response::pong() // just ack
        }

        Command::Sign { tx, chain, amount, recipient, tx_type } => {
            disp.clear(BinaryColor::Off).ok();

            // show tx type or default
            let type_str = tx_type.as_deref().unwrap_or("TX");
            Text::new(&format!("CONFIRM {}?", type_str), Point::new(0, 10), style).draw(disp).ok();

            // show amount if provided
            if let Some(amt) = &amount {
                Text::new(&format!("{} XLM", amt), Point::new(0, 24), style).draw(disp).ok();
            } else {
                Text::new(&format!("{} tx", chain), Point::new(0, 24), style).draw(disp).ok();
            }

            // show recipient if provided
            if let Some(to) = &recipient {
                let short = if to.len() > 12 {
                    format!("{}..{}", &to[..6], &to[to.len()-4..])
                } else {
                    to.clone()
                };
                Text::new(&format!("To: {}", short), Point::new(0, 38), style).draw(disp).ok();
            }

            Text::new("[OK]        [NO]", Point::new(0, 54), style).draw(disp).ok();
            disp.flush().ok();

            loop {
                if btn_confirm.is_low().unwrap_or(false) {
                    FreeRtos::delay_ms(50);

                    // animated signing spinner
                    for frame in 0..12 {
                        draw_spinner(disp, frame, "SIGNING...");
                        FreeRtos::delay_ms(100);
                    }

                    let sig = wallet.sign(&tx, &chain);

                    // checkmark animation
                    draw_checkmark(disp);
                    FreeRtos::delay_ms(1000);

                    // show tx details
                    disp.clear(BinaryColor::Off).ok();
                    let type_str = tx_type.as_deref().unwrap_or("TX");
                    Text::new(&format!("{} COMPLETE", type_str), Point::new(10, 15), style).draw(disp).ok();
                    Text::new(&format!("{} XLM", amount.as_deref().unwrap_or("?")), Point::new(10, 32), style).draw(disp).ok();
                    if let Some(to) = &recipient {
                        let short = if to.len() > 12 {
                            format!("{}..{}", &to[..6], &to[to.len()-4..])
                        } else {
                            to.clone()
                        };
                        Text::new(&format!("-> {}", short), Point::new(10, 48), style).draw(disp).ok();
                    }
                    disp.flush().ok();
                    FreeRtos::delay_ms(2000);

                    disp.clear(BinaryColor::Off).ok();
                    Text::new("WALLET READY", Point::new(0, 10), style).draw(disp).ok();
                    Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
                    disp.flush().ok();

                    return Response::signature(&sig);
                }
                if btn_reject.is_low().unwrap_or(false) {
                    FreeRtos::delay_ms(50);

                    // animated rejection X
                    draw_rejection(disp);
                    FreeRtos::delay_ms(1500);

                    disp.clear(BinaryColor::Off).ok();
                    Text::new("WALLET READY", Point::new(0, 10), style).draw(disp).ok();
                    Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
                    disp.flush().ok();

                    return Response::error("user rejected");
                }
                FreeRtos::delay_ms(10);
            }
        }
    }
}
