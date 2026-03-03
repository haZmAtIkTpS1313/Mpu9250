#![no_std]
#![no_main]

mod fmt;
mod mpu;

use embassy_executor::Spawner;
#[cfg(not(feature = "defmt"))]
use panic_halt as _;
#[cfg(feature = "defmt")]
use {defmt_rtt as _, panic_probe as _};

use embassy_stm32::bind_interrupts;
use embassy_stm32::i2c::{Config, ErrorInterruptHandler, EventInterruptHandler, I2c};
use embassy_stm32::peripherals::I2C1;
use embassy_stm32::time::Hertz;
use crate::{fmt::info, mpu::Mpu};

bind_interrupts!(struct Irqs {
    I2C1_EV => EventInterruptHandler<I2C1>;
    I2C1_ER => ErrorInterruptHandler<I2C1>;
});





#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    let i2c = I2c::new( 
        p.I2C1,
        p.PB8,
        p.PB9,
        Irqs,
        p.DMA1_CH6,
        p.DMA1_CH5,
        { 
            let mut cfg = Config::default();
            cfg.scl_pullup = true;
            cfg.sda_pullup = true;
            cfg.frequency = Hertz(400_000);
            cfg
        }
    );

    let mut acc_buff = [0.0,0.0,0.0];
    let mut gyro_buff = [0.0,0.0,0.0];

    let mut mpu = Mpu::new(i2c, 0x68);
    mpu.begin().await;

    info!("Reading values");
    loop {
        mpu.read(&mut acc_buff, &mut gyro_buff).await; 
        info!(
            "Acceleration: {}, {}, {}), Rotation: {}, {}, {})",
            acc_buff[0], acc_buff[1], acc_buff[2],
            gyro_buff[0], gyro_buff[1], gyro_buff[2],
        );

    }


}

