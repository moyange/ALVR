use crate::dashboard::ServerRequest;
use eframe::egui::Ui;

pub fn debug_tab_ui(ui: &mut Ui) -> Option<ServerRequest> {
    let mut request = None;

    ui.label(
        "下方按钮用于录制 ALVR 串流，不适用于游戏实况录制。录制游戏请使用头显或桌面 VR 输出等其他方式。",
    );

    ui.columns(4, |ui| {
        if ui[0].button("捕获帧").clicked() {
            request = Some(ServerRequest::CaptureFrame);
        }

        if ui[1].button("插入 IDR 帧").clicked() {
            request = Some(ServerRequest::InsertIdr);
        }

        if ui[2].button("开始录制").clicked() {
            request = Some(ServerRequest::StartRecording);
        }

        if ui[3].button("停止录制").clicked() {
            request = Some(ServerRequest::StopRecording);
        }
    });

    request
}
