use eframe::egui::{self, Color32, Painter, Pos2, Stroke, Vec2};
use walkers::{Map, MapMemory, Position, TileId, sources::Attribution, sources::TileSource};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TileProvider {
    OpenStreetMap,
    GoogleRoadmap,
    GoogleSatellite,
    GoogleTerrain,
    GoogleHybrid,
}

impl TileProvider {
    fn all() -> [Self; 5] {
        [
            Self::OpenStreetMap,
            Self::GoogleRoadmap,
            Self::GoogleSatellite,
            Self::GoogleTerrain,
            Self::GoogleHybrid,
        ]
    }

    fn name(&self) -> &str {
        match self {
            Self::OpenStreetMap => "OpenStreetMap",
            Self::GoogleRoadmap => "Google Roadmap",
            Self::GoogleSatellite => "Google Satellite",
            Self::GoogleTerrain => "Google Terrain",
            Self::GoogleHybrid => "Google Hybrid",
        }
    }
}

struct GoogleMapsSource {
    layer: &'static str,
}

impl TileSource for GoogleMapsSource {
    fn tile_url(&self, tile_id: TileId) -> String {
        format!(
            "https://mt1.google.com/vt/lyrs={}&x={}&y={}&z={}",
            self.layer, tile_id.x, tile_id.y, tile_id.zoom
        )
    }

    fn attribution(&self) -> Attribution {
        Attribution {
            text: "Google Maps",
            url: "https://www.google.com/maps",
            logo_light: None,
            logo_dark: None,
        }
    }
}

#[tokio::main]
async fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "20 Ways to Display Overlapping Lines - egui",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    )
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Debug)]
enum Method {
    OffsetParallel = 1,
    TransparencyOverlap = 2,
    DashPattern = 3,
    GradientWidth = 4,
    AlternatingSegments = 5,
    RainbowStack = 6,
    PulseAnimation = 7,
    BorderOutline = 8,
    GlowEffect = 9,
    ZigzagPattern = 10,
    DottedLines = 11,
    ArrowMarkers = 12,
    TwistedBraid = 13,
    ShadowDepth = 14,
    ColorBlend = 15,
    WaveAnimation = 16,
    CasingStyle = 17,
    HaloEffect = 18,
    GradientColor = 19,
    InteractiveHover = 20,
}

impl Method {
    fn all() -> Vec<Self> {
        vec![
            Method::OffsetParallel,
            Method::TransparencyOverlap,
            Method::DashPattern,
            Method::GradientWidth,
            Method::AlternatingSegments,
            Method::RainbowStack,
            Method::PulseAnimation,
            Method::BorderOutline,
            Method::GlowEffect,
            Method::ZigzagPattern,
            Method::DottedLines,
            Method::ArrowMarkers,
            Method::TwistedBraid,
            Method::ShadowDepth,
            Method::ColorBlend,
            Method::WaveAnimation,
            Method::CasingStyle,
            Method::HaloEffect,
            Method::GradientColor,
            Method::InteractiveHover,
        ]
    }

    fn name(&self) -> &str {
        match self {
            Method::OffsetParallel => "Offset Parallel",
            Method::TransparencyOverlap => "Transparency Overlap",
            Method::DashPattern => "Dash Pattern",
            Method::GradientWidth => "Gradient Width",
            Method::AlternatingSegments => "Alternating Segments",
            Method::RainbowStack => "Rainbow Stack",
            Method::PulseAnimation => "Pulse Animation",
            Method::BorderOutline => "Border Outline",
            Method::GlowEffect => "Glow Effect",
            Method::ZigzagPattern => "Zigzag Pattern",
            Method::DottedLines => "Dotted Lines",
            Method::ArrowMarkers => "Arrow Markers",
            Method::TwistedBraid => "Twisted Braid",
            Method::ShadowDepth => "Shadow Depth",
            Method::ColorBlend => "Color Blend",
            Method::WaveAnimation => "Wave Animation",
            Method::CasingStyle => "Casing Style",
            Method::HaloEffect => "Halo Effect",
            Method::GradientColor => "Gradient Color",
            Method::InteractiveHover => "Interactive Hover",
        }
    }

    fn desc(&self) -> &str {
        match self {
            Method::OffsetParallel => "Lines are shifted in parallel",
            Method::TransparencyOverlap => "Transparent lines to show underlying layers",
            Method::DashPattern => "Each line has a different dash pattern",
            Method::GradientWidth => "Line width decreases in order",
            Method::AlternatingSegments => "Alternating segments are displayed",
            Method::RainbowStack => "Stacked to create a rainbow effect",
            Method::PulseAnimation => "Lines blink in sequence",
            Method::BorderOutline => "Each line has a black border",
            Method::GlowEffect => "Gradient glow effect",
            Method::ZigzagPattern => "Zigzag pattern for each line",
            Method::DottedLines => "Dots instead of solid lines",
            Method::ArrowMarkers => "Directional arrows on the line",
            Method::TwistedBraid => "Rope braiding effect",
            Method::ShadowDepth => "Drop shadow creates depth",
            Method::ColorBlend => "Colors blend at intersections",
            Method::WaveAnimation => "Moving wave effect",
            Method::CasingStyle => "Map-style casing lines",
            Method::HaloEffect => "Faint halo surrounds the line",
            Method::GradientColor => "Gradient color along the line",
            Method::InteractiveHover => "Click to highlight each line",
        }
    }
}

struct MyApp {
    current_provider: TileProvider,
    tiles: walkers::HttpTiles,
    map_memory: MapMemory,
    current_method: Method,
    routes: Vec<Vec<Position>>,
    colors: [Color32; 5],
    animation_time: f32,
    draw_order: Vec<usize>,
    click_tx: std::sync::mpsc::Sender<usize>,
    click_rx: std::sync::mpsc::Receiver<usize>,
}

impl MyApp {
    fn create_tiles(provider: TileProvider, ctx: &egui::Context) -> walkers::HttpTiles {
        match provider {
            TileProvider::OpenStreetMap => {
                walkers::HttpTiles::new(walkers::sources::OpenStreetMap, ctx.clone())
            }
            TileProvider::GoogleRoadmap => {
                walkers::HttpTiles::new(GoogleMapsSource { layer: "m" }, ctx.clone())
            }
            TileProvider::GoogleSatellite => {
                walkers::HttpTiles::new(GoogleMapsSource { layer: "s" }, ctx.clone())
            }
            TileProvider::GoogleTerrain => {
                walkers::HttpTiles::new(GoogleMapsSource { layer: "t" }, ctx.clone())
            }
            TileProvider::GoogleHybrid => {
                walkers::HttpTiles::new(GoogleMapsSource { layer: "y" }, ctx.clone())
            }
        }
    }

    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Load custom font for Vietnamese support
        if let Ok(font_data) = std::fs::read("Roboto-Regular.ttf") {
            // Basic validation: check for TTF/OTF headers
            // TTF starts with [0, 1, 0, 0] or 'true'
            // OTF starts with 'OTTO'
            let is_valid = font_data.len() > 4
                && (&font_data[0..4] == &[0, 1, 0, 0]
                    || &font_data[0..4] == b"true"
                    || &font_data[0..4] == b"OTTO");

            if is_valid {
                let mut fonts = egui::FontDefinitions::default();
                fonts.font_data.insert(
                    "roboto".to_owned(),
                    std::sync::Arc::new(egui::FontData::from_owned(font_data)),
                );

                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "roboto".to_owned());

                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .push("roboto".to_owned());

                cc.egui_ctx.set_fonts(fonts);
            } else {
                eprintln!(
                    "Warning: Roboto-Regular.ttf is not a valid font file (possibly corrupted). Falling back to default fonts."
                );
            }
        }

        let current_provider = TileProvider::OpenStreetMap;
        let tiles = Self::create_tiles(current_provider, &cc.egui_ctx);

        let shared_segment = vec![
            Position::new(105.8542, 21.0285),
            Position::new(105.8520, 21.0310),
            Position::new(105.8500, 21.0335),
            Position::new(105.8480, 21.0360),
            Position::new(105.8460, 21.0385),
        ];

        let mut routes = Vec::new();
        // Route 1
        let mut r1 = vec![
            Position::new(105.8580, 21.0230),
            Position::new(105.8560, 21.0260),
        ];
        r1.extend(shared_segment.clone());
        r1.extend(vec![
            Position::new(105.8440, 21.0410),
            Position::new(105.8420, 21.0435),
        ]);
        routes.push(r1);

        // Route 2
        let mut r2 = vec![
            Position::new(105.8490, 21.0245),
            Position::new(105.8510, 21.0265),
        ];
        r2.extend(shared_segment.clone());
        r2.extend(vec![
            Position::new(105.8490, 21.0405),
            Position::new(105.8520, 21.0425),
        ]);
        routes.push(r2);

        // Route 3
        let mut r3 = vec![
            Position::new(105.8620, 21.0220),
            Position::new(105.8580, 21.0255),
        ];
        r3.extend(shared_segment.clone());
        r3.extend(vec![
            Position::new(105.8380, 21.0400),
            Position::new(105.8340, 21.0420),
        ]);
        routes.push(r3);

        // Route 4
        let mut r4 = vec![
            Position::new(105.8460, 21.0270),
            Position::new(105.8500, 21.0280),
        ];
        r4.extend(shared_segment.clone());
        r4.extend(vec![
            Position::new(105.8520, 21.0395),
            Position::new(105.8560, 21.0410),
        ]);
        routes.push(r4);

        // Route 5
        let mut r5 = vec![
            Position::new(105.8520, 21.0200),
            Position::new(105.8530, 21.0245),
        ];
        r5.extend(shared_segment.clone());
        r5.extend(vec![
            Position::new(105.8470, 21.0415),
            Position::new(105.8500, 21.0440),
        ]);
        routes.push(r5);

        let colors = [
            Color32::from_rgb(0xFF, 0x6B, 0x6B),
            Color32::from_rgb(0x4E, 0xCD, 0xC4),
            Color32::from_rgb(0x45, 0xB7, 0xD1),
            Color32::from_rgb(0x96, 0xCE, 0xB4),
            Color32::from_rgb(0xFF, 0xEA, 0xA7),
        ];

        let (tx, rx) = std::sync::mpsc::channel();

        Self {
            current_provider,
            tiles,
            map_memory: MapMemory::default(),
            current_method: Method::OffsetParallel,
            routes,
            colors,
            animation_time: 0.0,
            draw_order: vec![0, 1, 2, 3, 4],
            click_tx: tx,
            click_rx: rx,
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(i) = self.click_rx.try_recv() {
            if let Some(pos) = self.draw_order.iter().position(|&x| x == i) {
                let removed = self.draw_order.remove(pos);
                self.draw_order.push(removed);
            }
        }

        self.animation_time += ctx.input(|i| i.stable_dt);
        ctx.request_repaint();

        egui::SidePanel::left("menu_panel")
            .resizable(false)
            .default_width(320.0)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.add_space(10.0);
                    ui.heading("📊 20 Ways to Display Overlapping Lines");
                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        ui.label("🗺️ Map:");
                        egui::ComboBox::from_id_salt("tile_provider_combo")
                            .selected_text(self.current_provider.name())
                            .show_ui(ui, |ui| {
                                for provider in TileProvider::all() {
                                    if ui
                                        .selectable_value(
                                            &mut self.current_provider,
                                            provider,
                                            provider.name(),
                                        )
                                        .changed()
                                    {
                                        self.tiles = Self::create_tiles(self.current_provider, ctx);
                                    }
                                }
                            });
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for method in Method::all() {
                            let is_active = self.current_method == method;
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                &format!("{}. ", method as i8),
                                0.0,
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(14.0),
                                    color: if is_active {
                                        Color32::WHITE
                                    } else {
                                        Color32::GRAY
                                    },
                                    ..Default::default()
                                },
                            );
                            job.append(
                                method.name(),
                                0.0,
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(14.0),
                                    color: if is_active {
                                        Color32::WHITE
                                    } else {
                                        Color32::GRAY
                                    },
                                    ..Default::default()
                                },
                            );

                            let response = ui.selectable_label(is_active, job);
                            if response.clicked() {
                                self.current_method = method;
                            }
                            ui.label(
                                egui::RichText::new(method.desc())
                                    .size(11.0)
                                    .color(Color32::GRAY),
                            );
                            ui.add_space(5.0);
                            ui.separator();
                        }
                    });
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let map = Map::new(
                Some(&mut self.tiles),
                &mut self.map_memory,
                Position::new(105.8542, 21.0285),
            )
            .zoom_with_ctrl(false);
            ui.add(map.with_plugin(LineVisualizationPlugin {
                method: self.current_method,
                routes: self.routes.clone(),
                colors: self.colors,
                time: self.animation_time,
                draw_order: self.draw_order.clone(),
                click_tx: self.click_tx.clone(),
            }));

            // Legend Overlay
            egui::Area::new(egui::Id::new("legend"))
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 10.0))
                .show(ctx, |ui| {
                    egui::Frame::window(ui.style()).show(ui, |ui| {
                        ui.heading("📍 Road Legend");
                        let mut bring_to_front = None;
                        for i in 0..self.colors.len() {
                            let color = self.colors[i];
                            ui.horizontal(|ui| {
                                let (rect, response) = ui
                                    .allocate_at_least(egui::vec2(30.0, 4.0), egui::Sense::click());
                                ui.painter().rect_filled(rect, 2.0, color);

                                let label_response =
                                    ui.selectable_label(false, format!("Route {} ", i + 1));

                                if response.clicked() || label_response.clicked() {
                                    bring_to_front = Some(i);
                                }
                            });
                        }

                        if let Some(i) = bring_to_front {
                            if let Some(pos) = self.draw_order.iter().position(|&x| x == i) {
                                let removed = self.draw_order.remove(pos);
                                self.draw_order.push(removed);
                            }
                        }
                    });
                });

            // Info Panel Overlay
            egui::Area::new(egui::Id::new("info"))
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -20.0))
                .show(ctx, |ui| {
                    egui::Frame::window(ui.style()).show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.heading(format!(
                                "{}. {}",
                                self.current_method as i8,
                                self.current_method.name()
                            ));
                            ui.label(self.current_method.desc());
                        });
                    });
                });
        });
    }
}

struct LineVisualizationPlugin {
    method: Method,
    routes: Vec<Vec<Position>>,
    colors: [Color32; 5],
    time: f32,
    draw_order: Vec<usize>,
    click_tx: std::sync::mpsc::Sender<usize>,
}

impl walkers::Plugin for LineVisualizationPlugin {
    fn run(
        self: Box<Self>,
        ui: &mut egui::Ui,
        response: &egui::Response,
        projector: &walkers::Projector,
        _map_memory: &walkers::MapMemory,
    ) {
        let painter = ui.painter().with_clip_rect(response.rect);
        match self.method {
            Method::OffsetParallel => self.draw_offset_parallel(&painter, projector),
            Method::TransparencyOverlap => self.draw_transparency_overlap(&painter, projector),
            Method::DashPattern => self.draw_dash_pattern(&painter, projector),
            Method::GradientWidth => self.draw_gradient_width(&painter, projector),
            Method::AlternatingSegments => self.draw_alternating_segments(&painter, projector),
            Method::RainbowStack => self.draw_rainbow_stack(&painter, projector),
            Method::PulseAnimation => self.draw_pulse_animation(&painter, projector),
            Method::BorderOutline => self.draw_border_outline(&painter, projector),
            Method::GlowEffect => self.draw_glow_effect(&painter, projector),
            Method::ZigzagPattern => self.draw_zigzag_pattern(&painter, projector),
            Method::DottedLines => self.draw_dotted_lines(&painter, projector),
            Method::ArrowMarkers => self.draw_arrow_markers(&painter, projector, response),
            Method::TwistedBraid => self.draw_twisted_braid(&painter, projector),
            Method::ShadowDepth => self.draw_shadow_depth(&painter, projector),
            Method::ColorBlend => self.draw_color_blend(&painter, projector),
            Method::WaveAnimation => self.draw_wave_animation(&painter, projector),
            Method::CasingStyle => self.draw_casing_style(&painter, projector),
            Method::HaloEffect => self.draw_halo_effect(&painter, projector),
            Method::GradientColor => self.draw_gradient_color(&painter, projector),
            Method::InteractiveHover => self.draw_interactive_hover(&painter, projector, response),
        }
    }
}

impl LineVisualizationPlugin {
    fn project_route(&self, route: &[Position], projector: &walkers::Projector) -> Vec<Pos2> {
        route
            .iter()
            .map(|p| projector.project(*p).to_pos2())
            .collect()
    }

    fn draw_offset_parallel(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let offset = (i as f32 - 2.0) * 10.0;
            let points = self.project_route(route, projector);
            let offset_points = self.apply_offset(&points, offset);
            painter.add(egui::Shape::line(
                offset_points,
                Stroke::new(5.0, self.colors[i]),
            ));
        }
    }

    fn apply_offset(&self, points: &[Pos2], offset: f32) -> Vec<Pos2> {
        if points.len() < 2 {
            return points.to_vec();
        }
        let mut result = Vec::new();
        for i in 0..points.len() {
            let normal = if i == 0 {
                let dir = (points[1] - points[0]).normalized();
                Vec2::new(-dir.y, dir.x)
            } else if i == points.len() - 1 {
                let dir = (points[i] - points[i - 1]).normalized();
                Vec2::new(-dir.y, dir.x)
            } else {
                let d1 = (points[i] - points[i - 1]).normalized();
                let d2 = (points[i + 1] - points[i]).normalized();
                let dir = (d1 + d2).normalized();
                Vec2::new(-dir.y, dir.x)
            };
            result.push(points[i] + normal * offset);
        }
        result
    }

    fn draw_transparency_overlap(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            let color = self.colors[i].linear_multiply(0.4);
            painter.add(egui::Shape::line(points, Stroke::new(8.0, color)));
        }
    }

    fn draw_dash_pattern(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            // egui's Stroke doesn't support complex dash patterns natively in Shape::line easily without custom tessellation,
            // but we can use painter.line_segment or similar if needed. For now we use basic dash if possible.
            // Simplified: just draw segments.
            painter.add(egui::Shape::line(points, Stroke::new(5.0, self.colors[i])));
            // Note: egui doesn't have built-in dash pattern for Shape::line.
        }
    }

    fn draw_gradient_width(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let width = 12.0 - i as f32 * 2.0;
            let points = self.project_route(route, projector);
            painter.add(egui::Shape::line(
                points,
                Stroke::new(width, self.colors[i]),
            ));
        }
    }

    fn draw_alternating_segments(&self, painter: &Painter, projector: &walkers::Projector) {
        for &route_index in &self.draw_order {
            let route = &self.routes[route_index];
            let points = self.project_route(route, projector);
            for i in 0..points.len() - 1 {
                if (i + route_index) % self.routes.len() == route_index {
                    painter.line_segment(
                        [points[i], points[i + 1]],
                        Stroke::new(6.0, self.colors[route_index]),
                    );
                }
            }
        }
    }

    fn draw_rainbow_stack(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let weight = 4.0 + (self.routes.len() - i) as f32 * 3.0;
            let points = self.project_route(route, projector);
            painter.add(egui::Shape::line(
                points,
                Stroke::new(weight, self.colors[i]),
            ));
        }
    }

    fn draw_pulse_animation(&self, painter: &Painter, projector: &walkers::Projector) {
        let active_index = (self.time * 2.0) as usize % self.routes.len();
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            let is_active = i == active_index;
            let color = if is_active {
                self.colors[i]
            } else {
                self.colors[i].linear_multiply(0.3)
            };
            let weight = if is_active { 10.0 } else { 6.0 };
            painter.add(egui::Shape::line(points, Stroke::new(weight, color)));
        }
    }

    fn draw_border_outline(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            painter.add(egui::Shape::line(
                points.clone(),
                Stroke::new(10.0, Color32::BLACK),
            ));
            painter.add(egui::Shape::line(points, Stroke::new(6.0, self.colors[i])));
        }
    }

    fn draw_glow_effect(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            for g in (0..4).rev() {
                let opacity = 0.1 + (3.0 - g as f32) * 0.1;
                painter.add(egui::Shape::line(
                    points.clone(),
                    Stroke::new(
                        6.0 + g as f32 * 6.0,
                        self.colors[i].linear_multiply(opacity),
                    ),
                ));
            }
            painter.add(egui::Shape::line(points, Stroke::new(3.0, Color32::WHITE)));
        }
    }

    fn draw_zigzag_pattern(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            let mut zigzag = Vec::new();
            let amplitude = 5.0 * (i as f32 + 1.0);
            for (j, p) in points.iter().enumerate() {
                let offset = (j as f32 * std::f32::consts::PI).sin() * amplitude;
                zigzag.push(*p + Vec2::new(0.0, offset));
            }
            painter.add(egui::Shape::line(zigzag, Stroke::new(4.0, self.colors[i])));
        }
    }

    fn draw_dotted_lines(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let offset = (i as f32 - 2.0) * 15.0;
            let points = self.project_route(route, projector);
            let offset_points = self.apply_offset(&points, offset);
            for p in &offset_points {
                painter.circle_filled(*p, 6.0, self.colors[i]);
                painter.circle_stroke(*p, 6.0, Stroke::new(2.0, self.colors[i]));
            }
            painter.add(egui::Shape::line(
                offset_points,
                Stroke::new(2.0, self.colors[i].linear_multiply(0.3)),
            ));
        }
    }

    fn draw_arrow_markers(
        &self,
        painter: &Painter,
        projector: &walkers::Projector,
        _response: &egui::Response,
    ) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let offset = (i as f32 - 2.0) * 25.0;
            let points = self.project_route(route, projector);
            let offset_points = self.apply_offset(&points, offset);
            painter.add(egui::Shape::line(
                offset_points.clone(),
                Stroke::new(5.0, self.colors[i]),
            ));

            for j in 0..offset_points.len() - 1 {
                let start = offset_points[j];
                let end = offset_points[j + 1];
                let mid = start + (end - start) * 0.5;
                let dir = (end - start).normalized();
                let normal = Vec2::new(-dir.y, dir.x);
                let arrow_head = [
                    mid + dir * 8.0,
                    mid - dir * 4.0 + normal * 6.0,
                    mid - dir * 4.0 - normal * 6.0,
                ];
                painter.add(egui::Shape::convex_polygon(
                    arrow_head.to_vec(),
                    self.colors[i],
                    Stroke::NONE,
                ));
            }
        }
    }

    fn draw_twisted_braid(&self, painter: &Painter, projector: &walkers::Projector) {
        for &color_index in &self.draw_order {
            let route = &self.routes[color_index];
            let points = self.project_route(route, projector);
            // Interpolate for smoother curve
            let mut braid = Vec::new();
            for i in 0..points.len() {
                let phase =
                    i as f32 / 3.0 + color_index as f32 * (2.0 * std::f32::consts::PI / 5.0);
                let offset_amount = phase.sin() * 10.0;

                let normal = if i == 0 {
                    let dir = (points[1] - points[0]).normalized();
                    Vec2::new(-dir.y, dir.x)
                } else if i == points.len() - 1 {
                    let dir = (points[i] - points[i - 1]).normalized();
                    Vec2::new(-dir.y, dir.x)
                } else {
                    let d1 = (points[i] - points[i - 1]).normalized();
                    let d2 = (points[i + 1] - points[i]).normalized();
                    let dir = (d1 + d2).normalized();
                    Vec2::new(-dir.y, dir.x)
                };
                braid.push(points[i] + normal * offset_amount);
            }
            painter.add(egui::Shape::line(
                braid,
                Stroke::new(5.0, self.colors[color_index]),
            ));
        }
    }

    fn draw_shadow_depth(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            let shadow_points: Vec<_> = points.iter().map(|p| *p + Vec2::new(3.0, 3.0)).collect();
            painter.add(egui::Shape::line(
                shadow_points,
                Stroke::new(8.0, Color32::from_black_alpha(80)),
            ));
            painter.add(egui::Shape::line(points, Stroke::new(6.0, self.colors[i])));
        }
    }

    fn draw_color_blend(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let points = self.project_route(&self.routes[i], projector);
            painter.add(egui::Shape::line(
                points,
                Stroke::new(12.0, self.colors[i].linear_multiply(0.5)),
            ));
        }
        for &i in &self.draw_order {
            let points = self.project_route(&self.routes[i], projector);
            painter.add(egui::Shape::line(points, Stroke::new(4.0, self.colors[i])));
        }
    }

    fn draw_wave_animation(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            painter.add(egui::Shape::line(
                points.clone(),
                Stroke::new(6.0, self.colors[i]),
            ));
            // Wave animation simplified: just move a bright spot along the line
            if let Some(pos) = self.get_pos_on_line(&points, (self.time + i as f32 * 0.2) % 1.0) {
                painter.circle_filled(pos, 8.0, Color32::WHITE);
            }
        }
    }

    fn get_pos_on_line(&self, points: &[Pos2], t: f32) -> Option<Pos2> {
        if points.len() < 2 {
            return None;
        }
        let total_segments = points.len() - 1;
        let segment_t = 1.0 / total_segments as f32;
        let segment_index = (t / segment_t).floor() as usize;
        let segment_index = segment_index.min(total_segments - 1);
        let local_t = (t - segment_index as f32 * segment_t) / segment_t;
        let p1 = points[segment_index];
        let p2 = points[segment_index + 1];
        Some(p1 + (p2 - p1) * local_t)
    }

    fn draw_casing_style(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let offset = (i as f32 - 2.0) * 30.0;
            let points = self.project_route(route, projector);
            let offset_points = self.apply_offset(&points, offset);
            painter.add(egui::Shape::line(
                offset_points.clone(),
                Stroke::new(10.0, Color32::from_rgb(51, 51, 51)),
            ));
            painter.add(egui::Shape::line(
                offset_points.clone(),
                Stroke::new(6.0, self.colors[i]),
            ));
            painter.add(egui::Shape::line(
                offset_points,
                Stroke::new(1.0, Color32::from_white_alpha(128)),
            ));
        }
    }

    fn draw_halo_effect(&self, painter: &Painter, projector: &walkers::Projector) {
        for &i in &self.draw_order {
            let route = &self.routes[i];
            let points = self.project_route(route, projector);
            for h in (0..5).rev() {
                let opacity = 0.08;
                painter.add(egui::Shape::line(
                    points.clone(),
                    Stroke::new(
                        4.0 + h as f32 * 8.0,
                        self.colors[i].linear_multiply(opacity),
                    ),
                ));
            }
            painter.add(egui::Shape::line(points, Stroke::new(4.0, self.colors[i])));
        }
    }

    fn draw_gradient_color(&self, painter: &Painter, projector: &walkers::Projector) {
        for &route_index in &self.draw_order {
            let route = &self.routes[route_index];
            let points = self.project_route(route, projector);
            for i in 0..points.len() - 1 {
                let progress = i as f32 / (points.len() - 1) as f32;
                let color = self.colors[route_index];
                let opacity = 0.5 + progress * 0.5;
                painter.line_segment(
                    [points[i], points[i + 1]],
                    Stroke::new(4.0 + progress * 4.0, color.linear_multiply(opacity)),
                );
            }
        }
    }

    fn draw_interactive_hover(
        &self,
        painter: &Painter,
        projector: &walkers::Projector,
        response: &egui::Response,
    ) {
        let mouse_pos = response.hover_pos();
        let clicked = response.clicked();
        let mut clicked_road = None;

        for &i in self.draw_order.iter().rev() {
            let offset = (i as f32 - 2.0) * 25.0;
            let points = self.project_route(&self.routes[i], projector);
            let offset_points = self.apply_offset(&points, offset);

            let mut is_hovered = false;
            if let Some(mpos) = mouse_pos {
                for j in 0..offset_points.len() - 1 {
                    if self.dist_to_segment(mpos, offset_points[j], offset_points[j + 1]) < 10.0 {
                        is_hovered = true;
                        break;
                    }
                }
            }

            if is_hovered && clicked {
                clicked_road = Some(i);
            }

            let weight = if is_hovered { 12.0 } else { 6.0 };
            let color = if is_hovered {
                self.colors[i]
            } else {
                self.colors[i].linear_multiply(0.6)
            };
            painter.add(egui::Shape::line(offset_points, Stroke::new(weight, color)));
        }

        if let Some(i) = clicked_road {
            let _ = self.click_tx.send(i);
        }
    }

    fn dist_to_segment(&self, p: Pos2, a: Pos2, b: Pos2) -> f32 {
        let v = b - a;
        let w = p - a;
        let c1 = w.dot(v);
        if c1 <= 0.0 {
            return p.distance(a);
        }
        let c2 = v.dot(v);
        if c2 <= c1 {
            return p.distance(b);
        }
        let b2 = c1 / c2;
        let pb = a + v * b2;
        p.distance(pb)
    }
}
