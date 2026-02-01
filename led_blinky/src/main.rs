#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f4xx_hal::{
    gpio::{Output, PushPull},
    pac,
    prelude::*,
};

#[cfg(feature = "ccmram")]
#[link_section = ".ccmram"]
static mut CCM_EXAMPLE: [u8; 64] = [0; 64];

/// LED pins on STM32F469I-Discovery (from BSP):
/// - LD1 (Green):  PG6
/// - LD2 (Orange): PD4
/// - LD3 (Red):    PD5
/// - LD4 (Blue):   PK3

#[entry]
fn main() -> ! {
    let peripherals = pac::Peripherals::take().unwrap();
    let _cp = cortex_m::Peripherals::take().unwrap();

    // Setup clocks
    let rcc = peripherals.RCC.constrain();

    // Switch to HSI (Internal 16MHz RC Oscillator)
    // This removes dependencies on External Crystal (HSE) initialization
    // and High-Speed Power/Voltage scaling, which are common failure points on "cold boot".
    let clocks = rcc.cfgr.sysclk(16.MHz()).freeze();

    // Setup GPIO ports - this should enable clocks via HAL
    let gpiod = peripherals.GPIOD.split();
    let gpiog = peripherals.GPIOG.split();
    let gpiok = peripherals.GPIOK.split();

    // Configure LED pins as outputs
    let mut led_green = gpiog.pg6.into_push_pull_output(); // LD1
    let mut led_orange = gpiod.pd4.into_push_pull_output(); // LD2
    let mut led_red = gpiod.pd5.into_push_pull_output(); // LD3
    let mut led_blue = gpiok.pk3.into_push_pull_output(); // LD4

    // Get system frequency for timing calculations
    let freq = clocks.hclk().raw();

    // Touch CCM so the linker keeps the section (requires --features ccmram)
    #[cfg(feature = "ccmram")]
    unsafe {
        CCM_EXAMPLE[0] = 0xA5;
    }

    // Blink pattern with ACTIVE-HIGH (set_high = ON, set_low = OFF)
    loop {
        // Blink all LEDs together
        blink_all(
            &mut led_green,
            &mut led_orange,
            &mut led_red,
            &mut led_blue,
            freq,
        );

        // // Sequential blink
        // sequential_blink(
        //     &mut led_green,
        //     &mut led_orange,
        //     &mut led_red,
        //     &mut led_blue,
        //     freq,
        // );

        // // Running light effect
        // running_light(
        //     &mut led_green,
        //     &mut led_orange,
        //     &mut led_red,
        //     &mut led_blue,
        //     freq,
        // );
    }
}

fn delay_ms(ms: u32, freq: u32) {
    let cycles_per_ms = freq / 1000;
    let cycles = ms * cycles_per_ms;
    cortex_m::asm::delay(cycles);
}

fn blink_all(
    green: &mut stm32f4xx_hal::gpio::PG6<Output<PushPull>>,
    orange: &mut stm32f4xx_hal::gpio::PD4<Output<PushPull>>,
    red: &mut stm32f4xx_hal::gpio::PD5<Output<PushPull>>,
    blue: &mut stm32f4xx_hal::gpio::PK3<Output<PushPull>>,
    freq: u32,
) {
    // ACTIVE-HIGH: set_high() = ON, set_low() = OFF
    // Turn on all LEDs
    green.set_high();
    orange.set_high();
    red.set_high();
    blue.set_high();
    delay_ms(500, freq);

    // Turn off all LEDs
    green.set_low();
    orange.set_low();
    red.set_low();
    blue.set_low();
    delay_ms(500, freq);
}

fn sequential_blink(
    green: &mut stm32f4xx_hal::gpio::PG6<Output<PushPull>>,
    orange: &mut stm32f4xx_hal::gpio::PD4<Output<PushPull>>,
    red: &mut stm32f4xx_hal::gpio::PD5<Output<PushPull>>,
    blue: &mut stm32f4xx_hal::gpio::PK3<Output<PushPull>>,
    freq: u32,
) {
    // ACTIVE-HIGH: set_high() = ON, set_low() = OFF
    for _ in 0..2 {
        green.set_high();
        delay_ms(200, freq);
        green.set_low();

        orange.set_high();
        delay_ms(200, freq);
        orange.set_low();

        red.set_high();
        delay_ms(200, freq);
        red.set_low();

        blue.set_high();
        delay_ms(200, freq);
        blue.set_low();
    }
}

fn running_light(
    green: &mut stm32f4xx_hal::gpio::PG6<Output<PushPull>>,
    orange: &mut stm32f4xx_hal::gpio::PD4<Output<PushPull>>,
    red: &mut stm32f4xx_hal::gpio::PD5<Output<PushPull>>,
    blue: &mut stm32f4xx_hal::gpio::PK3<Output<PushPull>>,
    freq: u32,
) {
    // ACTIVE-HIGH: set_high() = ON, set_low() = OFF
    let leds_on = [
        (true, false, false, false), // Green
        (false, true, false, false), // Orange
        (false, false, true, false), // Red
        (false, false, false, true), // Blue
        (false, false, true, false), // Red
        (false, true, false, false), // Orange
    ];

    for (g, o, r, b) in leds_on.iter() {
        if *g {
            green.set_high();
        } else {
            green.set_low();
        }
        if *o {
            orange.set_high();
        } else {
            orange.set_low();
        }
        if *r {
            red.set_high();
        } else {
            red.set_low();
        }
        if *b {
            blue.set_high();
        } else {
            blue.set_low();
        }
        delay_ms(300, freq);
    }
}
