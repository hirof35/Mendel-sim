use eframe::egui;
use rand::Rng;

// --- 遺伝子ロジック ---
#[derive(Clone, Copy, PartialEq)]
enum Allele { Dominant, Recessive }

struct Genotype(Allele, Allele);

impl Genotype {
    fn is_dominant(&self) -> bool {
        match (self.0, self.1) {
            (Allele::Recessive, Allele::Recessive) => false,
            _ => true,
        }
    }

    fn sample_allele(&self) -> Allele {
        if rand::thread_rng().gen_bool(0.5) { self.0 } else { self.1 }
    }

    fn cross(p1: &Genotype, p2: &Genotype) -> Genotype {
        Genotype(p1.sample_allele(), p2.sample_allele())
    }
}

// --- GUIアプリケーションの状態管理 ---
struct MendelApp {
    sim_count: i32,
    dominant_count: usize,
    recessive_count: usize,
    has_run: bool,
}

impl Default for MendelApp {
    fn default() -> Self {
        Self {
            sim_count: 1000,
            dominant_count: 0,
            recessive_count: 0,
            has_run: false,
        }
    }
}

impl MendelApp {
    fn run_simulation(&mut self) {
        let f1 = Genotype(Allele::Dominant, Allele::Recessive); // Aa
        let mut dom = 0;
        let mut rec = 0;

        for _ in 0..self.sim_count {
            let f2 = Genotype::cross(&f1, &f1);
            if f2.is_dominant() { dom += 1; } else { rec += 1; }
        }
        self.dominant_count = dom;
        self.recessive_count = rec;
        self.has_run = true;
    }
}

// 日本語フォントを設定する関数
fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // プロジェクトルートに配置したフォントファイルをバイナリとして読み込む
    // ※ 別の日本語フォントを使う場合は、ここのファイル名とパスを変更してください
    let font_data = include_bytes!("../NotoSansJP-Regular.ttf");

    fonts.font_data.insert(
        "my_japanese_font".to_owned(),
        egui::FontData::from_owned(font_data.to_vec()),
    );

    // 最優先（Proportional / Monospace 両方）で日本語フォントを使うように設定
    fonts.families.get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "my_japanese_font".to_owned());
        
    fonts.families.get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .insert(0, "my_japanese_font".to_owned());

    ctx.set_fonts(fonts);
}

// --- GUIの描画ロジック ---
impl eframe::App for MendelApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🧬 メンデルの法則 シミュレーター (F2世代)");
            ui.separator();

            // 設定エリア
            ui.horizontal(|ui| {
                ui.label("試行回数:");
                ui.add(egui::Slider::new(&mut self.sim_count, 10..=50000));
            });

            ui.add_space(10.0);

            // 実行ボタン
            if ui.button("⚡ シミュレーション実行").clicked() {
                self.run_simulation();
            }

            ui.add_space(20.0);

            // 結果表示エリア
            if self.has_run {
                let total = (self.dominant_count + self.recessive_count) as f32;
                let dom_ratio = self.dominant_count as f32 / total;
                let rec_ratio = self.recessive_count as f32 / total;

                ui.columns(2, |columns| {
                    columns[0].vertical(|ui| {
                        ui.colored_label(egui::Color32::LIGHT_BLUE, "🟢 優性形質 (丸: AA/Aa)");
                        ui.label(format!("個体数: {} つ", self.dominant_count));
                        ui.label(format!("割合: {:.2}%", dom_ratio * 100.0));
                    });
                    columns[1].vertical(|ui| {
                        ui.colored_label(egui::Color32::LIGHT_YELLOW, "🟤 劣性形質 (しわ: aa)");
                        ui.label(format!("個体数: {} つ", self.recessive_count));
                        ui.label(format!("割合: {:.2}%", rec_ratio * 100.0));
                    });
                });

                ui.add_space(15.0);

                let actual_ratio = self.dominant_count as f64 / self.recessive_count as f64;
                ui.label(format!("実際の比率 (優性 : 劣性) = {:.3} : 1", actual_ratio));
                ui.weak("（理論値は 3.000 : 1）");

                ui.add_space(15.0);

                // 割合バーの描画
                ui.label("📊 表現型の比率バー");
                let available_width = ui.available_width();
                let bar_height = 24.0;
                
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(available_width, bar_height), 
                    egui::Sense::hover()
                );

                let dom_width = available_width * dom_ratio;
                let dom_rect = egui::Rect::from_min_size(rect.min, egui::vec2(dom_width, bar_height));
                ui.painter().rect_filled(dom_rect, 4.0, egui::Color32::from_rgb(60, 120, 200));

                let rec_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + dom_width, rect.min.y), 
                    egui::vec2(available_width - dom_width, bar_height)
                );
                ui.painter().rect_filled(rec_rect, 4.0, egui::Color32::from_rgb(200, 160, 60));
            }
        });
    }
}

// --- メイン関数 ---
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([450.0, 380.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "メンデルの法則シミュレーター",
        options,
        Box::new(|cc| {
            // アプリ起動時に日本語フォントを適用
            setup_custom_fonts(&cc.egui_ctx);
            Box::new(MendelApp::default())
        }),
    )
}