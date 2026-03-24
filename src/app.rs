use crate::BResult;
use crate::comm::{Comm, CommStatus};

use eframe::{App, Frame};
use eframe::egui::{CentralPanel, Context, Grid, TextEdit};


pub struct BlCfg {
    pub comm: Comm,
    pub mac_par: String,
    pub name: String,
    pub version: String,
    pub mac: String,
    pub script: bool
}

impl Default for BlCfg {
    fn default() -> Self {
        BlCfg {
            comm: Comm::default(),
            mac_par: "".into(),
            name: "".into(),
            version: "".into(),
            mac: "".into(),
            script: false
        }
    }
}

impl BlCfg {
    fn factory_reset(&mut self) {
        match self.comm.cmd("SF,2".into()) {
            Ok(r) if !r.contains("Err") => {
                self.comm.disconnect();
                println!("noice");
            },
            Ok(r) => println!("aaaaa, {:?}", r),
            Err(e) => println!("aaaaaaaaaaaaaaaa {:?}", e)
        }
    }
    fn config(&mut self) -> BResult<()> {
        let cm = &mut self.comm;

        cm.cmd("SB,07,00,00,01".into())?;
        cm.cmd("SR,00C0".into())?;
        cm.cmd("SS,C0".into())?;
        cm.cmd(format!("S-,{}", self.name))?;
        cm.cmd("R,1".into())?;

        cm.disconnect();

        Ok(())
    }
    fn prog(&mut self) -> BResult<()> {
        let cm = &mut self.comm;

        cm.cmd(format!("C,0,{}", self.mac_par))?;
        cm.cmd("B".into())?;

        if self.script {
            let script =
                "WC\
                WW\
                @PW_ON\
                C\
                SM,1,0008\
                @TMR1\
                R,1\
                @CONN\
                SM,1,0000\
                \u{1B}";

            let script: Vec<String> = script
                .lines()
                .map(|s| (*s).into())
                .collect();

            for command in script {
                cm.cmd(command)?;
            }
        }

        Ok(())
    }
    pub fn get_info(&mut self) -> BResult<()> {
        self.version = self.comm.cmd("v".into())?
            .lines()
            .next().unwrap_or("")
            .to_owned();
        let info = self.comm.cmd("D".into())?;
        let mut info = info.lines();
        self.mac = info
            .next().unwrap_or("")
            .split("=")
            .last().unwrap_or("")
            .to_owned();
        self.name = info
            .next().unwrap_or("")
            .split("=")
            .last().unwrap_or("")
            .split(&['-', '_'])
            .next().unwrap_or("")
            .to_owned();

        Ok(())
    }
}

impl App for BlCfg {
    fn update(&mut self, ctx: &Context, _frame: &mut Frame) {
        CentralPanel::default().show(ctx, |ui| {
            Grid::new("grid").show(ui, |ui| self.grid(ui));

            ui.separator();

            if matches!(self.comm.status, CommStatus::Connected(_)) {
                ui.label(format!("Versão: {}\nEndereço: {}", self.version, self.mac));

                ui.horizontal(|ui| {
                    ui.add(TextEdit::singleline(&mut self.name).desired_width(90.0));
                    ui.label("Nome");

                    ui.add_space(10.0);

                    ui.add(TextEdit::singleline(&mut self.mac_par).desired_width(90.0));
                    ui.label("Endereço do Par");
                });

                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Padrão de Fabrica").clicked() {
                        self.factory_reset();
                    }
                    if ui.button("Configurar").clicked() {
                        match self.config() {
                            Ok(()) => println!("aew"),
                            Err(e) => println!("aaa {:?}", e)
                        }
                    }
                });

                ui.horizontal(|ui| {
                    if ui.button("Programar").clicked() {
                        match self.prog() {
                            Ok(()) => println!("aew"),
                            Err(e) => println!("aaa {:?}", e)
                        }
                    }
                    ui.checkbox(&mut self.script, "Enviar Script de reconexão?");
                });
            } 
        });
    }
}
