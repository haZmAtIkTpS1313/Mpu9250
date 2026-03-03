use embassy_stm32::i2c::{I2c, Master};
use embassy_time::Timer;
use embassy_stm32::mode::Async;
use defmt::{debug, error,info};


pub struct Mpu<'a> {
    bus: I2c<'a, Async, Master>,
    slv_addr: u8,
    buff: [u8; 14],
}


impl<'a> Mpu<'a> {
    pub fn new( 
        bus:I2c<'a, Async, Master>,
        slv_addr: u8,
    ) -> Self {
        Self{bus, slv_addr, buff: [0; 14]}
    }

    async fn internal_write_register(&mut self, reg_addr: u8, value: u8) -> bool {
        let res = self.bus.write( 
            self.slv_addr,
            &[reg_addr, value],   
        ).await;

        match res {
            Ok(_) => {
                debug!("Bus write transfer success");
                true
            }
            Err(e) => {
                error!("Bus write transfer failed {:?}", e);
                false
            }
        }
    }


    async fn internal_read_register(&mut self, reg_addr: u8 ) -> Option<u8> {
        let mut data = [0u8];
        let res = self.bus.write_read( 
            self.slv_addr,
            &[reg_addr],
            &mut data,
        ).await;

        match res {
            Ok(_) => { 
                debug!("Bus read transfer succes");
                Some(data[0])
            }

            Err(e) => {
                error!("Bus read transfet succes failde {:?}", e);
                None
            }
        }
    }

    pub async fn begin(&mut self) {
        let Some(reg) = self.internal_read_register(0x75).await else {
            error!("Coukld not read WHO_AM_I register!");
            panic!("Failed to setup MPU!");
        };

        //register value  WHO_AM_I = 0x71 
        //register I2C_SLV3_CTRL  = 0x48
        //register WHO_AM_I = 0x75
        if reg != 0x71 && reg != 0x48 && reg!= 0x75 { 
            error!("Not an MPU {} ", reg);
            panic!("Failed to setup MPU!");
        }
        //register PWR_MGMT_1 = 0x6B
        if !self.internal_write_register(0x6B, 0x80).await { 
            error!("Failed to reset PWE_MGMT_1");
            panic!("Failed to setup MPU!");
        }

        Timer::after_millis(100).await;

        //register USER_CTRL  = 0x6A
        if !self.internal_write_register(0x6A, 0x00).await { 
            error!("Failed to disable I2C master mode on MPU ");
            panic!("Failed to setup MPU!");
        }

        //register SMPLRT_DIV = 0x19
        if !self.internal_write_register(0x19,0x01).await { 
            error!("Failed to set sample rate!");
            panic!("Failed to setup MPU!");
        }
        //register CONFIG = 0x1A
        if !self.internal_write_register(0x1A, 0x00).await {
            error!("Failed to set DLPF frequency!");
            panic!("Failed to setup MPU!");
        }
        //register GYRO_CONFIG = 0x1B
        if !self.internal_write_register(0x1B, 0x00).await {
            error!("Failed to reset GYRO_CONFIG");
            panic!("Failed to setup MPU!");
        }
        // register ACCEL_CONFIG = 0x1C
        if !self.internal_write_register(0x1C, 0x00).await { 
            error!("Failed to reset ACCEL_CONFIG ");
            panic!("Failed to setup MPU!");
        }
        //register ACCEL_CONFIG2 = 0x1D
        if !self.internal_write_register(0x1D, 0x00).await {
            error!("Failed to reset ACCEL_CONFIG2");
            panic!("Failed to setup MPU!");
        }

        Timer::after_millis(100).await;

        info!("MPU initialized");
    }

    pub async fn read(&mut self, acc_buff_ref: &mut [f32], gyro_buff_ref: &mut [f32]) { 
        assert_eq!(acc_buff_ref.len(),3);
        assert_eq!(gyro_buff_ref.len(), 3);

        let res = self.bus.write_read( 
            self.slv_addr,
            &[0x3B],
            &mut self.buff,
        ).await;

        match res { 
            Ok(_) => {
                debug!("Bus read raw succes! Fotmatting");
                let ax = ((self.buff[0] as i16) << 8 | (self.buff[1] as i16)) as f32 / 16384.0;
                let ay = ((self.buff[2] as i16) << 8 | (self.buff[3] as i16)) as f32 / 16384.0;
                let az = ((self.buff[4] as i16) << 8 | (self.buff[5] as i16)) as f32 / 16384.0;

                let gx = ((self.buff[8] as i16) << 8 | (self.buff[9] as i16)) as f32 / 131.0;
                let gy = ((self.buff[10] as i16) << 8 | (self.buff[11] as i16)) as f32 / 131.0;
                let gz = ((self.buff[12] as i16) << 8 | (self.buff[13] as i16)) as f32 / 131.0;

                acc_buff_ref[0] = ax;
                acc_buff_ref[1] = ay;
                acc_buff_ref[2] = az;

                gyro_buff_ref[0] = gx;
                gyro_buff_ref[1] = gy;
                gyro_buff_ref[2] = gz;

                debug!("Done");
            }
            Err(e) => {
                error!("Bus read transfer failed {:?}", e);
            }
        }
        Timer::after_millis(100).await;
    }
}