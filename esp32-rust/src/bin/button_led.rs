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

    println!("ESP32 booted — press the button to toggle blink speed");

    let mut fast = false;
    let mut last_state = button.is_high();

    loop {
        let pressed = button.is_low();
        if pressed && last_state {
            fast = !fast;
            println!("mode = {}", if fast { "FAST" } else { "SLOW" });
            delay.delay_millis(150);
        }
        last_state = !pressed;

        led.toggle();
        delay.delay_millis(if fast { 100 } else { 500 });
    }
}
