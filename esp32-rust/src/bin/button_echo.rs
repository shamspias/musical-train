#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, Level, Output, Pull},
    main,
};
use esp_println::println;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let mut led = Output::new(peripherals.GPIO2, Level::Low);
    let button = Input::new(peripherals.GPIO4, Pull::Up);
    let delay = Delay::new();

    println!("ESP32 booted — hold the button to light the LED");

    // Pull::Up means the pin reads HIGH when the button is NOT pressed,
    // and LOW when it IS pressed (because the button connects it to GND).
    let mut last_pressed = false;

    loop {
        let pressed = button.is_low();

        if pressed {
            led.set_high();
        } else {
            led.set_low();
        }

        if pressed != last_pressed {
            println!("button = {}", if pressed { "DOWN" } else { "UP" });
            last_pressed = pressed;
        }

        delay.delay_millis(10);
    }
}
