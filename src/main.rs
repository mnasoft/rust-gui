use eframe::egui;

#[derive(Default)]
struct MyApp {
    counter: i32,
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Мой первый Rust GUI");

            ui.label(format!("Счётчик: {}", self.counter));

            if ui.button("+1").clicked() {
                self.counter += 1;
            }

            if ui.button("-1").clicked() {
                self.counter -= 1;
            }
        });
        egui::Window::new("TEST").show(ui, |ui| {
            if ui
                .add(egui::Label::new("Hellow").sense(egui::Sense::click()))
                .clicked()
            {
                self.counter += 1;
            }
        });

        egui::Window::new("CWEST").show(ui, |ui| {
            if ui
                .add(egui::Label::new("Maylow").sense(egui::Sense::click()))
                .clicked()
            {
                self.counter -= 10;
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Rust GUI",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}
