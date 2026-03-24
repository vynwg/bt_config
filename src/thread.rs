use crate::BResult;

use std::time::Duration;
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::sync::mpsc::{channel, Sender, Receiver};

use serialport::SerialPort;


pub struct Thread {
    pub tx_ser: Sender<String>,
    tx_main: Sender<String>,
    rx_ser: Arc<Mutex<Receiver<String>>>,
    pub rx_main: Receiver<String>
}

impl Default for Thread {
	fn default() -> Self {
        let (tx_ser, rx_ser) = channel();
        let (tx_main, rx_main) = channel();
        
        Thread {
        	tx_ser, 
        	tx_main, 
        	rx_main, 
        	rx_ser: Arc::new(Mutex::new(rx_ser)) 
        }
    }
}

impl Thread {
	pub fn spawn(&mut self, mut ser: Box<dyn SerialPort>, baud: u64) -> BResult<()> {
        let tx_main = self.tx_main.clone();
        let rx_ser = self.rx_ser.clone();

        spawn(move || {
            let rx_ser = rx_ser.lock().unwrap();
            let mut tx_buff = "".to_owned();
            let mut rx_buff = "".to_owned();
            let base_t = 6400000/baud; // 100bytes*8bits/byte*1000ms/((baud [bits/s])/(8bits/byte)) = ms

            let mut handle_comm = || -> Result<bool, Box<dyn std::error::Error>> {
                tx_buff = rx_ser.recv()?;

                if tx_buff.contains("%exit") {
                    return Ok(false);
                }

                ser.write_all(tx_buff.as_bytes())?;
                ser.flush()?;

                sleep(Duration::from_millis(base_t));
                
                match ser.read_to_string(&mut rx_buff) {
                    Ok(b) => println!("Recebidos {:?} bytes", b),
                    Err(ref e) 
                        if e.kind() == std::io::ErrorKind::TimedOut => (),
                    Err(e) => return Err(Box::new(e))
                }

                tx_main.send(rx_buff.clone())?;
                rx_buff.clear();

                Ok(true)
            };

            loop {
                match handle_comm() {
                    Ok(cont) => if !cont { break; },
                    Err(e) => {
                        let _ = tx_main.send(format!("Erro na thread {:?}", e).to_owned());
                        println!("Erro na thread: {:?}", e);

                        if format!("{:?}", e) == "\"Timeout\"" {
                            continue;
                        }
                        break;
                    }
                }
            }
        });

        Ok(())
    }
}

