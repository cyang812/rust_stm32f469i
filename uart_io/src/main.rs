#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

use embedded_hal::serial::{Read, Write};
use stm32f4xx_hal::{
    gpio::Speed,
    pac,
    prelude::*,
    serial::{config::Config, Serial},
};

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();

    // Clocks: use HSI 16 MHz for reset-safe startup
    let rcc = dp.RCC.constrain();
    let clocks = rcc.cfgr.sysclk(16.MHz()).freeze();

    // USART6 on PG14/PG9
    let gpiog = dp.GPIOG.split();
    let tx = gpiog.pg14.into_alternate::<8>().speed(Speed::VeryHigh);
    let rx = gpiog
        .pg9
        .into_alternate::<8>()
        .internal_pull_up(true)
        .speed(Speed::VeryHigh);

    let serial = Serial::new(
        dp.USART6,
        (tx, rx),
        Config::default().baudrate(115_200.bps()),
        &clocks,
    )
    .unwrap();
    let (mut tx, mut rx) = serial.split();

    uart_write_str(
        &mut tx,
        "\r\nUART echo ready (USART6 PG14/PG9 @115200).\r\n",
    );
    uart_write_str(&mut tx, "Type and I will echo.\r\n");
    uart_write_str(&mut tx, "uart> ");

    let mut state = LineState::default();

    loop {
        if let Ok(b) = rx_read_byte(&mut rx) {
            handle_byte(&mut tx, &mut state, b);
        }
    }
}

fn uart_write_str<T>(tx: &mut T, s: &str)
where
    T: Write<u8>,
{
    for &b in s.as_bytes() {
        let _ = nb::block!(tx.write(b));
    }
}

fn rx_read_byte<R>(rx: &mut R) -> Result<u8, ()>
where
    R: Read<u8>,
{
    match rx.read() {
        Ok(b) => Ok(b),
        Err(nb::Error::WouldBlock) => Err(()),
        Err(nb::Error::Other(_)) => Err(()),
    }
}

#[derive(Default)]
struct LineState {
    last_was_cr: bool,
}

fn handle_byte<T>(tx: &mut T, state: &mut LineState, b: u8)
where
    T: Write<u8>,
{
    match b {
        b'\r' => {
            state.last_was_cr = true;
            uart_write_str(tx, "\r\n");
            uart_write_str(tx, "uart> ");
        }
        b'\n' => {
            if state.last_was_cr {
                state.last_was_cr = false;
            } else {
                uart_write_str(tx, "\r\n");
                uart_write_str(tx, "uart> ");
            }
        }
        _ => {
            state.last_was_cr = false;
            let _ = nb::block!(tx.write(b));
        }
    }
}
