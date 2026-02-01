# STM32F469I Discovery - Embedded Rust Projects

A collection of embedded Rust projects demonstrating various hardware resources on the **STM32F469I-Discovery** development kit.

## Overview

This repository contains embedded Rust projects showcasing different peripherals and features of the STM32F469I microcontroller. The **LED Blinky** app is the first confirmed working project and should be treated as the baseline/template for future apps.

- **LED Blinky** - Baseline app for new projects (GPIO + clocks + reset-safe startup)
- **UART I/O** - Serial communication and terminal interaction (planned)
- **Additional demos** - Timers, ADC, SPI, I2C, and more (TBD)

## Hardware Requirements

- **STM32F469I-Discovery** development board
- USB cable for programming and serial communication
- Rust toolchain with `thumbv7em-none-eabihf` target installed

## Software Requirements

- **Rust** - Install from [rustup.rs](https://rustup.rs/)
- **STM32CubeMX** (optional) - For device configuration
- **OpenOCD** or **probe-rs** - For device programming
- **arm-none-eabi-gdb** - For debugging

### Installation

1. **Install Rust toolchain:**

   ```bash
   rustup install stable
   rustup target add thumbv7em-none-eabihf
   ```

2. **Install probe-rs (recommended for STM32):**

   ```bash
   cargo install probe-rs-tools
   ```

3. **Clone this repository:**

   ```bash
   git clone <repository-url>
   cd rust_stm32f469i
   ```

## Project Structure

```
rust_stm32f469i/
├── README.md
├── Cargo.toml (workspace)
├── led_blinky/
│   ├── Cargo.toml
│   ├── src/
│   │   └── main.rs
│   └── README.md
├── uart_io/
│   ├── Cargo.toml
│   ├── src/
│   │   └── main.rs
│   └── README.md
└── .cargo/
    └── config.toml
```

## Projects

### 1. LED Blinky (Baseline)

The classic embedded systems "Hello World" project. This is the first verified working app and serves as the base/template for future projects.

**Features:**

- Toggle on-board LEDs
- Adjustable blink rate
- Multiple LED patterns

**Getting Started:**

```bash
cd led_blinky
cargo build --release
cargo run --release
```

**Optional CCM Example:**

```bash
cd led_blinky
cargo build --release --features ccmram
```

### 2. UART I/O

Serial communication demo with terminal interaction.

**Features:**

- Send and receive data over UART
- Terminal echo via ST-Link VCP (USART3, PB10/PB11)
- Simple prompt-based interaction

**Getting Started:**

```bash
cd uart_io
cargo build --release
cargo run --release
```

## Building & Flashing

### Flashing from WSL2 on Windows (usbipd-win)

If you are using WOA/WSL2, you can pass the on-board ST-Link USB device into WSL and flash from Linux tools:

1) Install usbipd-win on Windows (PowerShell as Admin):

```bash
winget install usbipd
```

1) Install flashing tools inside WSL (Ubuntu/Debian):

```bash
sudo apt update
sudo apt install stlink-tools openocd usbutils
```

1) Pass the ST-Link into WSL:

```bash
# PowerShell (Admin) on Windows
usbipd list

# Find the ST-Link row and note the BUSID (example: 3-5)
usbipd bind --busid 3-5
usbipd attach --wsl --busid 3-5
```

1) Verify in WSL:

```bash
lsusb
# You should see: STMicroelectronics ST-LINK/V2.x
```

1) Flash the firmware in WSL:

```bash
sudo st-info --probe
sudo st-flash --reset write your_firmware.bin 0x08000000
```

1) Detach the ST-Link from WSL when done (PowerShell as Admin):

```bash
usbipd detach --busid 3-5
```

### Using probe-rs (Recommended)

Build and flash a project in one command:

```bash
cd <project-folder>
cargo run --release
```

### Using OpenOCD

1. Start OpenOCD in a terminal:

   ```bash
   openocd -f interface/stlink-v2.cfg -f target/stm32f4x.cfg
   ```

2. In another terminal, build and flash:

   ```bash
   cd <project-folder>
   cargo build --release
   cargo flash --chip STM32F469NIx --release
   ```

### Using st-link Utility

```bash
cd <project-folder>
cargo build --release
arm-none-eabi-objcopy -O binary ./target/thumbv7em-none-eabihf/release/<project-name> ./target/thumbv7em-none-eabihf/release/<project-name>.bin
st-flash write ./target/thumbv7em-none-eabihf/release/<project-name>.bin 0x08000000
```

## Debugging

### With VS Code + Cortex-Debug Extension

1. Install the Cortex-Debug extension
2. Create a `.vscode/launch.json`:

   ```json
   {
       "version": "0.2.0",
       "configurations": [
           {
               "name": "Cortex Debug",
               "cwd": "${workspaceFolder}",
               "executable": "./target/thumbv7em-none-eabihf/debug/<project-name>",
               "type": "cortex-debug",
               "runToEntryPoint": "main",
               "servertype": "openocd",
               "configFiles": [
                   "interface/stlink-v2.cfg",
                   "target/stm32f4x.cfg"
               ]
           }
       ]
   }
   ```

3. Press `F5` to start debugging

## Serial Terminal Access

To view UART output from the board:

```bash
# Using minicom (Linux/Mac)
minicom -D /dev/ttyUSB0 -b 115200

# Using putty (Windows)
# COM port configuration: 115200 baud, 8 data bits, 1 stop bit, no parity
```

## STM32F469I Features Used

| Project | GPIO | UART | Timer | ADC | SPI | I2C |
|---------|------|------|-------|-----|-----|-----|
| LED Blinky | ✓ | - | ✓ | - | - | - |
| UART I/O | ✓ | ✓ | - | - | - | - |

## Resources

- **STM32F469I Datasheet**: [ARM Cortex-M4 MCU](https://www.st.com/en/microcontrollers-microprocessors/stm32f469ni.html)
- **Discovery Board Manual**: [User Guide](https://www.st.com/content/ccc/resource/technical/document/user_manual/13/c3/a9/2a/c8/eb/4e/fc/DM00318424.pdf)
- **Embedded Rust Book**: [The Embedded Rust Book](https://docs.rust-embedded.org/book/)
- **STM32F4 HAL**: [stm32f4xx-hal](https://crates.io/crates/stm32f4xx-hal)

## Development Tips

- **Check your setup:** `rustc --version && cargo --version`
- **Clean build:** `cargo clean && cargo build --release`
- **View disassembly:** `arm-none-eabi-objdump -d ./target/thumbv7em-none-eabihf/release/<project-name>`
- **Reduce binary size:** Use `strip`, `opt-level = "z"`, and `lto = true` in Cargo.toml

## Common Issues

### Flashing Fails

- Ensure ST-Link driver is installed
- Try resetting the board: unplug and replug USB
- Check USB cable is data-capable

### No Serial Output

- Verify baud rate matches project configuration (typically 115200)
- Confirm TX/RX pins are correct
- Check if UART peripheral is properly initialized

### Compilation Errors

- Ensure target is installed: `rustup target add thumbv7em-none-eabihf`
- Update dependencies: `cargo update`
- Clear cache: `cargo clean`

## Contributing

Feel free to add more projects or improve existing ones:

1. Create a new folder with your project
2. Follow the existing project structure
3. Add a descriptive README in the project folder
4. Submit a pull request

## License

[Choose your license - e.g., MIT, Apache-2.0, or GPL-3.0]

## Author

[cyang812@github](https://github.com/cyang812)

## References

- [Embedded Rust Community](https://www.rust-lang.org/what/wg-embedded/)
- [probe-rs Documentation](https://probe.rs/)
- [STM32 HAL Crate](https://crates.io/crates/stm32f4xx-hal)
