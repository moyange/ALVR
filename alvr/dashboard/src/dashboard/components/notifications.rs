use alvr_common::{LogEntry, LogSeverity};
use alvr_gui_common::theme::{self, log_colors};
use alvr_session::Settings;
use eframe::{
    egui::{self, Frame, Label, Layout, Panel, RichText, TextWrapMode, Ui},
    emath::Align,
    epaint::Color32,
};
use rand::seq::IndexedRandom;
use std::time::Duration;

#[cfg(target_arch = "wasm32")]
use instant::Instant;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

const TIMEOUT: Duration = Duration::from_secs(5);
const NO_NOTIFICATIONS_MESSAGE: &str = "暂无新通知";
const NOTIFICATION_TIPS: &[&str] = &[
    // The following tips are ordered roughtly in the order settings appear
    "如果更改设置后发生崩溃，请在“安装”中运行设置向导，并选择“重置设置”。",
    "部分设置默认收起。点击“展开”按钮查看子菜单。",
    "建议保持 ALVR 的默认音频设置，并在系统任务栏中调整默认音频设备。",
    "提高“视频→最大缓冲”可减少卡顿，但会增加延迟。",
    "某些显卡需要在 H264 和 HEVC 间切换，以避免崩溃或回退到软件编码。",
    "NVIDIA 显卡可尝试较高码率的 H264；AMD 显卡可尝试 HEVC。",
    "如果画面出现白色雪花，请尝试降低预设分辨率，并关闭视频注视点编码。",
    "提高“视频→颜色校正→锐化”可改善视觉清晰度。",
    "若外部控制器或追踪器与 ALVR 空间无法同步，可以在“头显→OpenVR 附加属性”中设置自定义追踪系统名称。",
    "要更改控制器的外观，请设置“头显→控制器→模拟模式”。",
    "ALVR 支持自定义按键绑定；如需帮助，请访问 Discord 社区。",
    "ALVR 支持手部追踪手势（预设→手部追踪交互→ALVR 绑定）。详细说明：https://github.com/alvr-org/ALVR/wiki/Hand-tracking-controller-bindings",
    "若不需要手部追踪手势，可在头显的控制器设置中关闭手部追踪交互，或启用仅触摸。",
    "可通过“头显→控制器→预测”微调控制器响应速度。",
    "如果手柄或手部模型的位置不准确，可调整左手柄的位置和旋转偏移（影响两个控制器）。",
    "使用外部追踪器或控制器时，请根据需要调整重新居中模式。",
    "要使用倾斜模式，请在头显的重新居中模式中选择倾斜。",
    "若经常出现画面异常，可尝试在连接设置中启用避免画面闪烁，但可能增加卡顿。",
    "可在连接设置中启用连接和断开时脚本，运行自定义命令或程序。",
    "报告故障时，可启用“高级→日志记录→日志写入磁盘”，日志保存在 session_log.txt。",
    "调试时可启用追踪、按键及触觉反馈日志，通过 ws://localhost:8082/api/events 获取数据。",
    "报告故障并共享日志时，可以启用“高级→日志记录→优先显示回溯”。",
    "切换“显示通知提示”可以快速查看下一条提示。",
    "可启用“高级→SteamVR 启动器→自动启动和关闭 SteamVR”。",
    "需要分享故障录像时，可启用循环视频文件来限制上传文件大小。",
    // Miscellaneous
    "如果头显未出现在设备列表，可能位于不同子网。请使用头显显示的 IP 手动添加设备。",
];

pub struct NotificationBar {
    message: String,
    current_level: LogSeverity,
    receive_instant: Instant,
    min_notification_level: LogSeverity,
    tip_message: Option<String>,
    expanded: bool,
}

impl NotificationBar {
    pub fn new() -> Self {
        Self {
            message: NO_NOTIFICATIONS_MESSAGE.into(),
            current_level: LogSeverity::Debug,
            receive_instant: Instant::now(),
            min_notification_level: LogSeverity::Debug,
            tip_message: None,
            expanded: false,
        }
    }

    pub fn update_settings(&mut self, settings: &Settings) {
        self.min_notification_level = settings.extra.logging.notification_level;

        if settings.extra.logging.show_notification_tip {
            if self.tip_message.is_none() {
                self.tip_message = NOTIFICATION_TIPS
                    .choose(&mut rand::rng())
                    .map(|s| format!("提示：{s}"));
            }
        } else {
            self.tip_message = None;
        }
    }

    pub fn push_notification(&mut self, event: LogEntry, from_dashboard: bool) {
        let now = Instant::now();
        let min_severity = if from_dashboard {
            if cfg!(debug_assertions) {
                LogSeverity::Debug
            } else {
                LogSeverity::Info
            }
        } else {
            self.min_notification_level
        };

        if event.severity >= min_severity
            && (now > self.receive_instant + TIMEOUT || event.severity >= self.current_level)
        {
            self.message = event.content;
            self.current_level = event.severity;
            self.receive_instant = now;
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let now = Instant::now();
        if now > self.receive_instant + TIMEOUT {
            self.message = self
                .tip_message
                .clone()
                .unwrap_or_else(|| NO_NOTIFICATIONS_MESSAGE.into());
            self.current_level = LogSeverity::Debug;
        }

        let (fg, bg) = match self.current_level {
            LogSeverity::Error => (Color32::BLACK, log_colors::ERROR_LIGHT),
            LogSeverity::Warning => (Color32::BLACK, log_colors::WARNING_LIGHT),
            LogSeverity::Info => (Color32::BLACK, log_colors::INFO_LIGHT),
            LogSeverity::Debug => (theme::FG, theme::LIGHTER_BG),
        };

        let mut bottom_bar = Panel::bottom("bottom_panel").frame(
            Frame::default()
                .inner_margin(egui::vec2(10.0, 5.0))
                .fill(bg),
        );
        let alignment = if !self.expanded {
            bottom_bar = bottom_bar.max_size(26.0);

            Align::TOP
        } else {
            Align::Center
        };
        let wrapping = if !self.expanded {
            TextWrapMode::Truncate
        } else {
            TextWrapMode::Wrap
        };

        bottom_bar.show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(alignment), |ui| {
                if !self.expanded {
                    if ui.small_button("展开").clicked() {
                        self.expanded = true;
                    }
                } else if ui.button("收起").clicked() {
                    self.expanded = false;
                }
                ui.with_layout(Layout::left_to_right(alignment), |ui| {
                    //A LayoutJob that has its TextWrapping updated to fill the available space would probably be a more elegant solution.
                    ui.add(
                        Label::new(RichText::new(&self.message).color(fg).size(12.0))
                            .wrap_mode(wrapping),
                    );
                })
            })
        });
    }
}
