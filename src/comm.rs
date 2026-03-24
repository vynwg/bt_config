use crate::BResult;
use crate::thread::Thread;

use serialport::{DataBits, StopBits, Parity, SerialPort};


#[derive(PartialEq)]
pub enum CommStatus {
    Disconnected,
    Connected(String),
    Failed(String)
}

impl std::fmt::Display for CommStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommStatus::Disconnected => write!(f, "Desconectado"),
            CommStatus::Connected(s) => write!(f, "Conectado {}", s),
            CommStatus::Failed(s) => write!(f, "Falha {}", s)
        }
    }
}

pub struct Comm {
    pub selected: String,
    pub ports: Vec<String>,
    pub baud: u32,
    pub data_bits: DataBits,
    pub parity: Parity,
    pub stop_bits: StopBits,
    pub status: CommStatus,
    serial: Option<Box<dyn SerialPort>>,
    thread: Thread
}

impl Comm {
    pub fn update_ports(&mut self) {
        self.ports = serialport::available_ports()
            .unwrap_or(vec![])
            .iter()
            .fold(vec![], |mut acc, e| {
                acc.push(e.port_name.clone());
                acc
            });
    }
    pub fn connect(&mut self) {
        match self.conn() {
            Ok(_) => println!("Conn ok"),
            Err(e) => println!("Erro {:?}", e)
        }
    }
    pub fn disconnect(&mut self) {
        self.serial = None;
        self.thread.tx_ser.send("%exit".into()).unwrap();
        self.status = CommStatus::Disconnected;
    }

    pub fn cmd_mode(&mut self) -> BResult<()> {
        let Thread { tx_ser, rx_main, .. } = &self.thread;

        tx_ser.send("$$$".into())?;
        let _ = rx_main.recv()?;

        tx_ser.send("\r\n".into())?;
        let _ = rx_main.recv()?;

        tx_ser.send("WP\r\n".into())?;
        let _ = rx_main.recv()?;

        Ok(())
    }
    pub fn cmd(&mut self, cmd: String) -> BResult<String> {
        let Thread { tx_ser, rx_main, .. } = &self.thread;

        tx_ser.send(cmd + "\r\n")?;
        Ok(rx_main.recv()?)
    }
    fn conn(&mut self) -> BResult<bool> {
        if self.serial.is_some() {
            return Ok(false);
        }

        let serial = serialport::new(self.selected.clone(), self.baud)
            .parity(self.parity)
            .data_bits(self.data_bits)
            .stop_bits(self.stop_bits)
            .open()?;
        
        self.serial = Some(serial);

        self.thread.spawn(self.serial.as_ref().unwrap().try_clone()?, self.baud.into())?;
        self.cmd_mode()?;

        self.status = CommStatus::Connected(self.selected.clone());

        Ok(true)
    }
}

impl Default for Comm {
    fn default() -> Self {
        let mut comm = Comm {
            selected: "".to_owned(),
            ports: vec![],
            serial: None,
            baud: 115200,
            data_bits: DataBits::Eight,
            parity: Parity::None,
            stop_bits: StopBits::One,
            status: CommStatus::Disconnected,
            thread: Thread::default()
        };
        
        comm.update_ports();
        comm
    }
}
