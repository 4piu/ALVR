use crate::dashboard::ServerRequest;
use eframe::egui::{RichText, Ui};

pub fn debug_tab_ui(
    ui: &mut Ui,
    is_recording: bool,
    recording_shortcut_text: &str,
) -> Option<ServerRequest> {
    let mut request = None;

    ui.label(
        "Recording from ALVR using the controls below is not suitable for capturing gameplay.
For that, use other means of recording, for example through headset or desktop VR output.",
    );

    ui.heading("Recording");
    ui.horizontal(|ui| {
        if is_recording {
            ui.label(RichText::new("● Recording").color(eframe::egui::Color32::RED));
        } else {
            ui.label("Not recording");
        }

        if !recording_shortcut_text.is_empty() {
            ui.label(format!("(shortcut: {recording_shortcut_text})"));
        }
    });
    if ui
        .button(if is_recording {
            "Stop recording"
        } else {
            "Start recording"
        })
        .clicked()
    {
        request = Some(if is_recording {
            ServerRequest::StopRecording
        } else {
            ServerRequest::StartRecording
        });
    }

    ui.separator();

    ui.columns(2, |ui| {
        if ui[0].button("Capture frame").clicked() {
            request = Some(ServerRequest::CaptureFrame);
        }

        if ui[1].button("Insert IDR").clicked() {
            request = Some(ServerRequest::InsertIdr);
        }
    });

    request
}
