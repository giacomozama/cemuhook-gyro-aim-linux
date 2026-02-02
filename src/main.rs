use std::fs;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use pad_motion::protocol::*;
use pad_motion::server::*;

// Default Configuration
struct AppConfig {
    sensitivity: f32,
    invert_x: f32,            // 1.0 or -1.0
    invert_y: f32,            // 1.0 or -1.0
    gravity_axis: u8,         // 0=X, 1=Y, 2=Z
    gravity_amount: f32,      // Usually 9.81
    polling_interval_ms: u16, // Too low will cause sluggish/choppy movement, too high will cause input lag
    device: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            sensitivity: 5.0,
            invert_x: 1.0,
            invert_y: 1.0,
            gravity_axis: 1,
            gravity_amount: 9.81,
            polling_interval_ms: 8,
            device: "/dev/input/mouse0".to_owned(),
        }
    }
}

impl AppConfig {
    fn load() -> Self {
        let mut config = AppConfig::default();
        if let Ok(raw_config) = fs::read_to_string("config.txt") {
            for line in raw_config.lines() {
                if let Some((key, value)) = line.split_once('=') {
                    match key {
                        "sensitivity" => {
                            config.sensitivity =
                                value.parse::<f32>().expect("Invalid sensitivity value")
                        }
                        "invert_x" => {
                            config.invert_x = value.parse::<f32>().expect("Invalid invert_x value")
                        }
                        "invert_y" => {
                            config.invert_y = value.parse::<f32>().expect("Invalid invert_y value")
                        }
                        "gravity_axis" => {
                            config.gravity_axis =
                                value.parse::<u8>().expect("Invalid gravity_axis value")
                        }
                        "gravity_amount" => {
                            config.gravity_amount =
                                value.parse::<f32>().expect("Invalid gravity_amount value")
                        }
                        "polling_interval_ms" => {
                            config.polling_interval_ms = value
                                .parse::<u16>()
                                .expect("Invalid polling_interval_ms value")
                        }
                        "device" => config.device = value.to_owned(),
                        _ => {}
                    }
                }
            }
        }
        config
    }
}

fn main() {
    let running = Arc::new(AtomicBool::new(true));

    ctrlc::set_handler({
        let running = running.clone();
        move || {
            running.store(false, Ordering::SeqCst);
        }
    })
    .expect("Error setting Ctrl-C handler");

    let server = Arc::new(Server::new(None, None).expect("Couldn't start server!"));

    let server_thread_join_handle = {
        let server = server.clone();
        server.start(running.clone())
    };

    let controller_info = ControllerInfo {
        slot_state: SlotState::Connected,
        device_type: DeviceType::FullGyro,
        connection_type: ConnectionType::USB,
        ..Default::default()
    };

    server.update_controller_info(controller_info);

    let AppConfig {
        sensitivity,
        invert_x,
        invert_y,
        gravity_axis,
        gravity_amount,
        polling_interval_ms,
        device,
    } = AppConfig::load();

    let mouse_deltas = Arc::new(Mutex::new((0i8, 0i8)));

    thread::spawn({
        let mouse_deltas = mouse_deltas.clone();
        let running = running.clone();
        move || {
            let mut mouse_file = fs::File::open(device).expect("Failed to open /dev/input/mouse0");
            let mut buffer = [0u8; 3];
            while running.load(Ordering::Relaxed) {
                match mouse_file.read_exact(&mut buffer) {
                    Ok(_) => {
                        let x_delta = buffer[1] as i8;
                        let y_delta = buffer[2] as i8;

                        if let Ok(mut deltas) = mouse_deltas.lock() {
                            deltas.0 += x_delta;
                            deltas.1 += y_delta;
                        }
                    }
                    Err(e) => {
                        eprintln!("Error reading from mouse file: {:?}", e);
                        thread::sleep(Duration::from_millis(100));
                    }
                }
            }
        }
    });

    println!("Server started - Ctrl+C to stop");

    let now = Instant::now();
    while running.load(Ordering::SeqCst) {
        let (x_delta_mouse, y_delta_mouse) = {
            if let Ok(mut mouse_deltas) = mouse_deltas.lock() {
                let current_mouse_deltas = *mouse_deltas;
                *mouse_deltas = (0, 0);
                current_mouse_deltas
            } else {
                (0, 0)
            }
        };

        let gyroscope_yaw = x_delta_mouse as f32 * sensitivity * invert_x;
        let gyroscope_pitch = y_delta_mouse as f32 * sensitivity * invert_y;

        // Apply Gravity Vector (Fixes the "X vs +" rotation issue)
        let (accelerometer_x, accelerometer_y, accelerometer_z) = match gravity_axis {
            0 => (gravity_amount, 0.0, 0.0), // X-Axis (Sideways)
            1 => (0.0, gravity_amount, 0.0), // Y-Axis (Upright/Pointer) <- DEFAULT
            _ => (0.0, 0.0, gravity_amount), // Z-Axis (Flat)
        };

        let controller_data = ControllerData {
            connected: true,
            motion_data_timestamp: now.elapsed().as_micros() as u64,

            accelerometer_x,
            accelerometer_y,
            accelerometer_z,

            gyroscope_pitch,
            gyroscope_yaw,
            gyroscope_roll: 0.0,

            ..Default::default()
        };

        server.update_controller_data(0, controller_data);
        std::thread::sleep(Duration::from_millis(polling_interval_ms as u64));
    }

    println!("Server stopped.");

    server_thread_join_handle.join().unwrap();
}
