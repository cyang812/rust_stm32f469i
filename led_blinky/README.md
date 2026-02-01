# LED Blinky Project (Baseline)

Classic "Hello World" for embedded systems - control and blink the on-board LEDs of the STM32F469I-Discovery board. This is the first verified working Rust app in this repo and serves as the baseline/template for future projects.

## Overview

This project demonstrates basic GPIO control by driving the four on-board LEDs with various blinking patterns:

- **All LEDs blink together**
- **Sequential LED blink** (one after another)
- **Running light effect** (LED travels in a pattern)

## LED Pins

The STM32F469I-Discovery board has four user-controllable LEDs:

| LED Color | GPIO Port | Pin | Polarity |
|-----------|-----------|-----|----------|
| Green     | GPIOG     | PG6 | Active High |
| Orange    | GPIOD     | PD4 | Active High |
| Red       | GPIOD     | PD5 | Active High |
| Blue      | GPIOK     | PK3 | Active High |

## Building

### Prerequisites

Ensure your Rust toolchain is set up:

```bash
rustup target add thumbv7em-none-eabihf
cargo install probe-rs-tools
```

### Compile

From the project root:

```bash
cargo build -p led_blinky --release
```

Or from the project directory:

```bash
cd led_blinky
cargo build --release
```

### Optional: Build with CCM Example

This enables a small buffer in CCM RAM to show placement works:

```bash
cd led_blinky
cargo build --release --features ccmram
```

## Flashing & Running

### With probe-rs (Recommended)

The `.cargo/config.toml` is already configured for probe-rs. Simply run:

```bash
cd led_blinky
cargo run --release
```

The board will be automatically detected, flashed, and the program will start.

### Manual Flashing with OpenOCD

Start OpenOCD in a terminal:

```bash
openocd -f interface/stlink-v2.cfg -f target/stm32f4x.cfg
```

In another terminal, build and flash:

```bash
cd led_blinky
cargo build --release
cargo flash --chip STM32F469NIx --release
```

## Project Structure

```
led_blinky/
├── Cargo.toml          # Project dependencies and metadata
├── README.md           # This file
├── build.rs            # Build script (handles memory.x and optional CCM)
├── ccmram.x            # Optional CCM RAM linker section
├── memory.x            # STM32F469NI memory layout
└── src/
    └── main.rs         # Main application code
```

## Code Overview

### Main Components

1. **Peripheral Setup**

- Initialize system clock (HSI 16 MHz)
- Configure GPIO ports D, G, K
- Simple cycle-based delay

1. **LED Control**
   - Blink all LEDs together with 500ms on/off
   - Sequential blink: light each LED for 200ms
   - Running light: create a traveling pattern

2. **Main Loop**
   - Repeats three blinking patterns continuously

## Customization

### Change Blink Speed

Modify the `delay_ms()` values in `src/main.rs`.

### Add More Patterns

Add new functions following the pattern of existing blink functions, then call them from the main loop.

### Control Individual LEDs

You can control LEDs individually anywhere in the code with `set_high()`, `set_low()`, or `toggle()`.

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `cortex-m` | 0.7 | ARM Cortex-M utilities |
| `cortex-m-rt` | 0.7 | Runtime for Cortex-M processors |
| `stm32f4xx-hal` | 0.19 | HAL for STM32F4 family |
| `panic-halt` | 0.2 | Panic handler |

## Binary Size

The release build is optimized for minimal size (see workspace Cargo.toml).

## Debugging

### View Assembly

```bash
arm-none-eabi-objdump -d ./target/thumbv7em-none-eabihf/release/led_blinky
```

### Enable Debug Output

If you want to add debugging capabilities, add UART functionality (see the `uart_io` project).

## Troubleshooting

### Board Not Detected

- Ensure ST-Link driver is installed
- Try unplugging and replugging the USB cable
- Check if another application has the serial port open

### LEDs Don't Blink

- Verify GPIO pins are correct
- Check that the system clock is initialized
- Ensure the STM32F469NI target is selected (not STM32F469II or other variants)
- Ensure `memory.x` RAM is 256 KB (stack must be in SRAM, not CCM)

### Build Errors

- Ensure `thumbv7em-none-eabihf` target is installed:

  ```bash
  rustup target add thumbv7em-none-eabihf
  ```

- Update dependencies:

  ```bash
  cargo update
  ```

## Next Steps

- Use this project as the base for new apps
- Add UART for debug prints
- Add button input handling for interactive LED control

## Resources

- [STM32F469I Datasheet](https://www.st.com/en/microcontrollers-microprocessors/stm32f469ni.html)
- [STM32F4 HAL Documentation](https://docs.rs/stm32f4xx-hal/)
- [Embedded Rust Book](https://docs.rust-embedded.org/book/)
- [Discovery Book - STM32F3](https://docs.rust-embedded.org/discovery/) (similar concepts)

## License

Same as parent project.
