#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output},
    main,
};
use esp_println::println;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let mut led = Output::new(peripherals.GPIO2, Level::Low);
    let delay = Delay::new();

    println!("ESP32 booted — starting blink");

    loop {
        led.set_high();
        delay.delay_millis(500);
        led.set_low();
        delay.delay_millis(500);
        println!("tick");
    }
}
