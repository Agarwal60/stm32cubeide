<h1 align="center">Stm32cubeide - STM32 Firmware IDE and Debugger on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-8957e5?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Stm32cubeide - STM32 HAL, peripheral configuration, ST-Link debugging, CubeMX integration</i></p>

<p align="center"><img src="./assets/cover.png" alt="Stm32cubeide on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Assistant</h2>

<p align="center">
  <a href="https://agarwal60.github.io/stm32cubeide/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Stm32cubeide

Stm32cubeide is STMicroelectronics' Eclipse-based integrated development environment for STM32 microcontrollers. It combines STM32CubeMX peripheral configuration, HAL and LL library code generation, GCC compilation, and ST-Link debugging into a single Windows application.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | 1280x1024 display | 1920x1080 display, USB port for ST-Link |
| Storage | 6 GB free space | 10 GB SSD space |
| Product-specific | ST-Link V2/V3 or compatible probe | On-board ST-Link with latest firmware |

## Recipes

### Recipe 1: Generate a blinky project from the device configuration

Start a new firmware project with a configured GPIO pin and generated HAL code.

1. Choose File > New > STM32 Project and select your target MCU in the MCU/MPU Selector.
2. Name the project, then open the .ioc file in the Device Configuration Tool.
3. Enable a GPIO output pin in Pinout view and set its mode in System Core > GPIO.
4. Press Ctrl+S to generate code, then build with Project > Build All.

**Gotcha:** Regenerating from the .ioc file overwrites code outside the USER CODE markers, so keep edits between the BEGIN and END comments.

### Recipe 2: Configure a UART peripheral and retarget printf

Set up a USART for serial output and route console output through it.

1. Enable USART2 in Asynchronous mode in the Pinout view of the .ioc file.
2. Set the baud rate under Connectivity > USART2 > Parameter Settings.
3. Generate code, then add a `__io_putchar` or `HAL_UART_Transmit` send routine inside the USER CODE blocks.
4. Open Window > Show View > Terminal to watch the COM port output.

**Gotcha:** The baud rate set in the .ioc must match the baud rate you select in the Terminal view, or output appears as garbage.

### Recipe 3: Set up clock tree with the Clock Configuration tab

Derive the correct system clock from the HSE or HSI source.

1. Open the Clock Configuration tab in the .ioc file.
2. Enter the target HCLK frequency in the HCLK field and confirm auto-solve prompts.
3. Select HSE as PLL source if using an external crystal, then set the PLL multipliers.
4. Generate code and verify the value of `SystemCoreClock` under Debug.

**Gotcha:** Requesting a PLL frequency above the datasheet maximum causes a red warning in the clock tree and a failed clock init at runtime.

### Recipe 4: Debug with breakpoints and live variable watches

Launch a debug session on the target and inspect register state.

1. Click the Debug button or choose Run > Debug Configurations and select STM32 Cortex-M C/C++ Application.
2. In the Debug perspective, set a breakpoint by double-clicking the gutter at a code line.
3. Run with F8, step with F6, and add variables to the Expressions view.
4. Open the Registers view to check peripheral and core register values.

**Gotcha:** Optimized builds reorder code, so a breakpoint may skip a line or a watch variable may show `<optimized out>`; switch to the Debug build configuration.

### Recipe 5: Import an existing STM32CubeMX .ioc and migrate to a new MCU

Reuse a configured project and retarget it to a different STM32 part.

1. Choose File > Import > General > Existing Projects into Workspace and point at the project folder.
2. Open the .ioc file and use the Device Configuration Tool's MCU selector to pick the new part.
3. Review pin conflicts highlighted in yellow or red in the Pinout view and remap as needed.
4. Regenerate code and rebuild the project.

**Gotcha:** Peripheral instances differ across MCU families, so a UART or timer number from the old part may not exist on the new one and is silently remapped.

### Recipe 6: Flash and verify with the ST-LINK programmer
​
Program a built binary to the target without entering a debug session.

1. Build the project to produce the .elf under the Debug or Release folder.
2. Choose Run > Run Configurations > STM32 C/C++ Application and select the ST-LINK probe.
3. Under the Debugger tab, confirm the SWD interface and reset mode.
4. Click Run to flash, then check the Console view for verification output.

**Gotcha:** A connection under Reset may fail if the target firmware disables the SWD pins; hold NRST or set Connect under Reset in the debugger options.

## FAQ

### How do I switch an existing STM32CubeIDE project between Debug and Release builds?

Right-click the project and choose Build Configurations > Set Active, then pick Debug or Release. The active build configuration determines which folder and compiler flags are used on the next build.
​
### Why does code generation fail after editing the .ioc file?

Code under the USER CODE BEGIN and USER CODE END markers is preserved, but edits outside those markers conflict with regeneration and may be overwritten. Move custom code into the protected blocks before regenerating.

### How do I attach the debugger to an already running target?

Open Run > Debug Configurations, pick the STM32 Cortex-M C/C++ Application entry, and in the Debugger tab enable the option to attach to the running target rather than resetting it. Confirm the probe is detected in the ST-LINK upgrade panel.

### Which ST-Link firmware version should I use with my probe?

Check the probe firmware in Help > ST-LINK Upgrade and update to the latest version offered for your probe model. Mismatched firmware can cause connection failures or missing SWO trace output.

## Notes

Stm32cubeide, STM32, STM32CubeMX, and ST-LINK are trademarks of STMicroelectronics. This page provides usage recipes for the Windows IDE; the software and toolchain are distributed by STMicroelectronics under its own license terms.

<!-- m:e221edfd22 -->

