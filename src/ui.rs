use crate::app::BlCfg;

use eframe::egui::{ComboBox, Ui};

use serialport::{DataBits, StopBits, Parity};

impl BlCfg {
    pub fn grid(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("⟳").clicked() {
                self.comm.update_ports();
            }
            ui.label(format!("Número de portas: {}", self.comm.ports.len()));
        });
        ui.label(format!("Status: {}", self.comm.status));
        ui.end_row();

        ComboBox::from_label("Porta")
            .selected_text(&*self.comm.selected)
            .show_ui(ui, |ui| {
                for port in self.comm.ports.iter() {
                    ui.selectable_value(&mut self.comm.selected, port.clone(), port);
                }
            });
        ComboBox::from_label("Velocidade")
            .selected_text(format!("{}", self.comm.baud))
            .show_ui(ui, |ui| {
                for baud in [9600, 19200, 28800, 38400, 57600, 76800, 115200, 230400, 460800, 576000, 921600] {
                    ui.selectable_value(&mut self.comm.baud, baud, format!("{}", baud));
                }
            });
        ui.end_row();

        ComboBox::from_label("Databits")
            .selected_text(format!("{}", u8::from(self.comm.data_bits)))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.comm.data_bits, DataBits::Five, "5");
                ui.selectable_value(&mut self.comm.data_bits, DataBits::Six, "6");
                ui.selectable_value(&mut self.comm.data_bits, DataBits::Seven, "7");
                ui.selectable_value(&mut self.comm.data_bits, DataBits::Eight, "8");
            });
        ComboBox::from_label("Paridade")
            .selected_text(match self.comm.parity {
                Parity::None => "Nenhuma",
                Parity::Odd => "Impar",
                Parity::Even => "Par"
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.comm.parity, Parity::None, "Nenhuma");
                ui.selectable_value(&mut self.comm.parity, Parity::Odd, "Impar");
                ui.selectable_value(&mut self.comm.parity, Parity::Even, "Par");
            });
        ui.end_row();

        ComboBox::from_label("Stopbits")
            .selected_text(format!("{}", u8::from(self.comm.stop_bits)))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.comm.stop_bits, StopBits::One, "1");
                ui.selectable_value(&mut self.comm.stop_bits, StopBits::Two, "2");
            });
        ui.horizontal(|ui| {
            if ui.button("Conectar").clicked() {
                let _ = self.comm.connect();
                let _ = self.get_info();
            }
            if ui.button("Desconectar").clicked() {
                self.comm.disconnect();
            }
        });
        ui.end_row();
    }
}

