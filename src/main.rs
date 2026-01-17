#![no_std]
#![no_main]

use arduino_hal::simple_pwm::IntoPwmPin;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    arduino_console::init_console(dp.USART0, pins.d0, pins.d1.into_output());
    let pwm = arduino_hal::simple_pwm::Timer1Pwm::new(
        dp.TC1,
        arduino_hal::simple_pwm::Prescaler::Prescale64,
    );
    
    let mut led = pins.d9.into_output().into_pwm(&pwm);
    led.enable();
    loop {
        for i in 0 .. 255 {
            led.set_duty(i).then_delay(10);
        }
        for i in (0 .. 255).rev() {
            led.set_duty(i).then_delay(10);
        }
    }
}

pub trait Delay {
    fn then_delay(&self, ms: u32) {
        arduino_hal::delay_ms(ms);
    } 
}

impl Delay for () {}