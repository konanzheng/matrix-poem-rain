//! omarchy-matrix-saver — a Matrix-style green digital rain screensaver.
//!
//! Runs as a fullscreen Wayland window. Any key press, mouse click, or
//! mouse movement dismisses it. Press `Ctrl+C` in a terminal to stop it.

use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowId, WindowLevel};

const CHARSET: &str = "ｦｧｨｩｪｫｬｭｮｯｰｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜﾝ0123456789Z:.=*+-<>¦";

// Common Chinese characters used for the random rain.
const CJK_CHARS: &str = "天地玄黄宇宙洪荒日月盈昃辰宿列张寒来暑往秋收冬藏闰余成岁律吕调阳云腾致雨露结为霜金生丽水玉出昆冈剑号巨阙珠称夜光果珍李柰菜重芥姜海咸河淡鳞潜羽翔龙师火帝鸟官人皇始制文字乃服衣裳推位让国有虞陶唐吊民伐罪周发殷汤坐朝问道垂拱平章爱育黎首臣伏戎羌遐迩一体率宾归王鸣凤在竹白驹食场化被草木赖及万方";

// Chinese poems that fall in dedicated columns. Each entry is one vertical line.
const POEMS: &[&str] = &[
    "床前明月光",
    "疑是地上霜",
    "举头望明月",
    "低头思故乡",
    "白日依山尽",
    "黄河入海流",
    "欲穷千里目",
    "更上一层楼",
    "春眠不觉晓",
    "处处闻啼鸟",
    "夜来风雨声",
    "花落知多少",
    "千山鸟飞绝",
    "万径人踪灭",
    "孤舟蓑笠翁",
    "独钓寒江雪",
    "明月松间照",
    "清泉石上流",
    "大漠孤烟直",
    "长河落日圆",
    "海上生明月",
    "天涯共此时",
    "会当凌绝顶",
    "一览众山小",
    "海内存知己",
    "天涯若比邻",
    "野火烧不尽",
    "春风吹又生",
    "但愿人长久",
    "千里共婵娟",
    "明月几时有",
    "把酒问青天",
    "长风破浪会有时",
    "直挂云帆济沧海",
    "天生我材必有用",
    "千金散尽还复来",
    "山重水复疑无路",
    "柳暗花明又一村",
    "落霞与孤鹜齐飞",
    "秋水共长天一色",
    "春江潮水连海平",
    "海上明月共潮生",
    "人生自古谁无死",
    "留取丹心照汗青",
    "不识庐山真面目",
    "只缘身在此山中",
    "问渠那得清如许",
    "为有源头活水来",
    "沉舟侧畔千帆过",
    "病树前头万木春",
    "大江东去浪淘尽",
    "千古风流人物",
];

const FALLBACK_FONTS: &[&str] = &[
    "/usr/share/fonts/TTF/MapleMono-NF-CN-Regular.ttf",
    "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf",
    "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
];

// ---------------------------------------------------------------------------
// Command line
// ---------------------------------------------------------------------------

struct Config {
    windowed: bool,
    duration: Option<f32>,
    fps: f32,
    font: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            windowed: false,
            duration: None,
            fps: 30.0,
            font: None,
        }
    }
}

fn print_help() {
    println!(
        "omarchy-matrix-saver — green digital rain screensaver

Usage: omarchy-matrix-saver [OPTIONS]

  --windowed          Run in a 960x600 window instead of fullscreen
  --duration <SECS>   Exit automatically after SECS seconds
  --fps <N>           Frames per second (default: 30)
  --font <PATH>       Use this font file instead of the system monospace font
  -h, --help          Show this help

Any key press, mouse click, or mouse movement exits the screensaver."
    );
}

fn parse_args() -> Config {
    let mut cfg = Config::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "--windowed" => cfg.windowed = true,
            "--duration" => {
                if let Some(v) = args.next() {
                    if let Ok(secs) = v.parse::<f32>() {
                        cfg.duration = Some(secs);
                    }
                }
            }
            "--fps" => {
                if let Some(v) = args.next() {
                    if let Ok(fps) = v.parse::<f32>() {
                        cfg.fps = fps.clamp(5.0, 120.0);
                    }
                }
            }
            "--font" => {
                if let Some(v) = args.next() {
                    cfg.font = Some(PathBuf::from(v));
                }
            }
            other => {
                eprintln!("Unknown argument: {other}");
                eprintln!("Try --help for usage.");
            }
        }
    }
    cfg
}

// ---------------------------------------------------------------------------
// Font + glyph atlas
// ---------------------------------------------------------------------------

fn resolve_font(cli: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = cli {
        if path.is_file() {
            return Some(path.to_path_buf());
        }
        eprintln!("Font not found: {}", path.display());
    }

    // Ask fontconfig for the system monospace font.
    if let Ok(out) = Command::new("fc-match")
        .args(["-f", "%{file}"])
        .arg("monospace")
        .output()
    {
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !path.is_empty() && Path::new(&path).is_file() {
            return Some(PathBuf::from(path));
        }
    }

    FALLBACK_FONTS
        .iter()
        .map(PathBuf::from)
        .find(|p| p.is_file())
}

struct GlyphBitmap {
    w: usize,
    h: usize,
    left: i32,
    top: i32,
    alpha: Vec<u8>,
}

struct Atlas {
    glyphs: Vec<GlyphBitmap>,
    advances: Vec<f32>,
    chars: Vec<char>,
    cell_w: usize,
    cell_h: usize,
}

impl Atlas {
    fn index_of(&self, c: char) -> Option<usize> {
        self.chars.iter().position(|&x| x == c)
    }
}

fn build_atlas(font: &FontVec, font_px: f32) -> Option<Atlas> {
    let scale = PxScale::from(font_px);
    let scaled = font.as_scaled(scale);
    let ascent = scaled.ascent();
    let cell_h = (ascent - scaled.descent()).ceil().max(1.0) as usize;

    let mut chars: Vec<char> = Vec::new();
    let all = CHARSET
        .chars()
        .chain(CJK_CHARS.chars())
        .chain(POEMS.iter().flat_map(|line| line.chars()));
    for c in all {
        if font.glyph_id(c).0 != 0 && !chars.contains(&c) {
            chars.push(c);
        }
    }
    if chars.is_empty() {
        chars = ('0'..='9').chain('A'..='Z').collect();
    }

    let mut max_advance = 0.0f32;
    let mut advances = Vec::with_capacity(chars.len());
    for &c in &chars {
        let advance = scaled.h_advance(font.glyph_id(c));
        advances.push(advance);
        max_advance = max_advance.max(advance);
    }
    let cell_w = (max_advance.ceil() as usize).max(1);

    let mut glyphs = Vec::with_capacity(chars.len());
    for &c in &chars {
        let gid = font.glyph_id(c);
        let glyph = gid.with_scale_and_position(scale, point(0.0, ascent));
        let mut bitmap = GlyphBitmap {
            w: 0,
            h: 0,
            left: 0,
            top: 0,
            alpha: Vec::new(),
        };
        if let Some(outlined) = font.outline_glyph(glyph) {
            let b = outlined.px_bounds();
            let left = b.min.x.floor() as i32;
            let top = b.min.y.floor() as i32;
            let w = (b.max.x.ceil() as i32 - left).max(0) as usize;
            let h = (b.max.y.ceil() as i32 - top).max(0) as usize;
            if w > 0 && h > 0 {
                let mut alpha = vec![0u8; w * h];
                outlined.draw(|x, y, coverage| {
                    let xi = x as usize;
                    let yi = y as usize;
                    if xi < w && yi < h {
                        alpha[yi * w + xi] = (coverage.clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                });
                bitmap = GlyphBitmap {
                    w,
                    h,
                    left,
                    top,
                    alpha,
                };
            }
        }
        glyphs.push(bitmap);
    }

    Some(Atlas {
        glyphs,
        advances,
        chars,
        cell_w,
        cell_h,
    })
}

#[allow(clippy::too_many_arguments)]
fn draw_glyph(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    glyph: &GlyphBitmap,
    origin_x: i32,
    origin_y: i32,
    color: (u8, u8, u8),
    intensity: f32,
) {
    if glyph.w == 0 || glyph.h == 0 || intensity <= 0.0 {
        return;
    }
    let base_x = origin_x + glyph.left;
    let base_y = origin_y + glyph.top;
    let cr = color.0 as f32 * intensity;
    let cg = color.1 as f32 * intensity;
    let cb = color.2 as f32 * intensity;

    for gy in 0..glyph.h {
        let py = base_y + gy as i32;
        if py < 0 || py >= height as i32 {
            continue;
        }
        let row = (py as usize) * width;
        let glyph_row = gy * glyph.w;
        for gx in 0..glyph.w {
            let a = glyph.alpha[glyph_row + gx];
            if a == 0 {
                continue;
            }
            let px = base_x + gx as i32;
            if px < 0 || px >= width as i32 {
                continue;
            }
            let t = (a as f32 / 255.0) * intensity;
            let dst = &mut pixels[row + px as usize];
            let dr = ((*dst >> 16) & 0xff) as f32;
            let dg = ((*dst >> 8) & 0xff) as f32;
            let db = (*dst & 0xff) as f32;
            let nr = (dr + (cr - dr) * t).clamp(0.0, 255.0) as u32;
            let ng = (dg + (cg - dg) * t).clamp(0.0, 255.0) as u32;
            let nb = (db + (cb - db) * t).clamp(0.0, 255.0) as u32;
            *dst = (nr << 16) | (ng << 8) | nb;
        }
    }
}

// ---------------------------------------------------------------------------
// Small deterministic RNG (xorshift64)
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 32) as u32
    }

    fn f32(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }

    fn range(&mut self, lo: usize, hi: usize) -> usize {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u32() as usize) % (hi - lo)
    }
}

// ---------------------------------------------------------------------------
// Matrix rain simulation
// ---------------------------------------------------------------------------

struct Column {
    head: f32,
    speed: f32,
    trail: usize,
    glyphs: Vec<u16>,
    /// Glyph indices of the poem line this column shows, if any.
    poem: Option<Vec<u16>>,
    /// Next character of the poem to place at the head.
    poem_pos: usize,
}

impl Column {
    fn take_glyph(&mut self, rng: &mut Rng, glyph_count: usize, poems: &[Vec<u16>]) -> u16 {
        if self.poem.is_some() {
            let finished = self.poem_pos >= self.poem.as_ref().map_or(0, Vec::len);
            if finished {
                if poems.is_empty() {
                    self.poem = None;
                } else {
                    let next = poems[rng.range(0, poems.len())].clone();
                    self.trail = next.len() + 6;
                    self.poem = Some(next);
                    self.poem_pos = 0;
                }
            }
            if let Some(line) = &self.poem {
                if self.poem_pos < line.len() {
                    let glyph = line[self.poem_pos];
                    self.poem_pos += 1;
                    return glyph;
                }
            }
        }
        rng.range(0, glyph_count) as u16
    }
}

struct Matrix {
    cols: usize,
    rows: usize,
    glyph_count: usize,
    columns: Vec<Column>,
    poems: Vec<Vec<u16>>,
    rng: Rng,
}

impl Matrix {
    fn new(
        cols: usize,
        rows: usize,
        glyph_count: usize,
        seed: u64,
        poems: Vec<Vec<u16>>,
    ) -> Self {
        let mut rng = Rng::new(seed);
        let columns = (0..cols)
            .map(|_| Self::random_column(&mut rng, rows, glyph_count, true, &poems))
            .collect();
        Self {
            cols,
            rows,
            glyph_count: glyph_count.max(1),
            columns,
            poems,
            rng,
        }
    }

    fn random_column(
        rng: &mut Rng,
        rows: usize,
        glyph_count: usize,
        initial: bool,
        poems: &[Vec<u16>],
    ) -> Column {
        let rows_f = rows.max(1) as f32;

        // About one in seven columns carries a poem instead of random glyphs.
        let poem = if !poems.is_empty() && rng.f32() < 0.14 {
            Some(poems[rng.range(0, poems.len())].clone())
        } else {
            None
        };

        let (head, speed, trail) = match &poem {
            Some(line) => (
                -(rng.f32() * rows_f * 0.5 + 1.0),
                2.2 + rng.f32() * 2.3,
                line.len() + 6,
            ),
            None => {
                let head = if initial {
                    // Start columns at different heights so the rain is already uneven.
                    rng.f32() * rows_f * 1.6 - rows_f
                } else {
                    -(rng.f32() * rows_f * 0.4 + 1.0)
                };
                let speed = 5.0 + rng.f32() * 11.0;
                let trail = 7 + rng.range(0, 22);
                (head, speed, trail)
            }
        };

        let glyphs = (0..rows)
            .map(|_| rng.range(0, glyph_count.max(1)) as u16)
            .collect();
        Column {
            head,
            speed,
            trail,
            glyphs,
            poem,
            poem_pos: 0,
        }
    }

    fn update(&mut self, dt: f32) {
        let rows = self.rows;
        if rows == 0 || self.cols == 0 {
            return;
        }
        let rows_f = rows as f32;
        let glyph_count = self.glyph_count;
        let rng = &mut self.rng;
        let poems = &self.poems;

        for col in &mut self.columns {
            let old_head = col.head;
            col.head += col.speed * dt;

            // Give every newly entered cell a fresh character.
            let from = old_head.floor() as i64 + 1;
            let to = col.head.floor() as i64;
            for r in from..=to {
                if r >= 0 && (r as usize) < rows {
                    let glyph = col.take_glyph(rng, glyph_count, poems);
                    col.glyphs[r as usize] = glyph;
                }
            }

            // Randomly mutate a few characters inside the trail.
            // Poem columns keep their text fixed so it stays readable.
            if col.poem.is_none() {
                let start = (col.head - col.trail as f32).max(0.0).ceil() as i64;
                let end = col.head.floor() as i64;
                if end >= start {
                    let span = (end - start + 1) as usize;
                    let mutations = rng.range(0, 3);
                    for _ in 0..mutations {
                        let r = start + rng.range(0, span) as i64;
                        if r >= 0 && (r as usize) < rows {
                            col.glyphs[r as usize] = rng.range(0, glyph_count) as u16;
                        }
                    }
                }
            }

            // Recycle the column when the whole trail has left the screen.
            if col.head - col.trail as f32 > rows_f {
                *col = Self::random_column(rng, rows, glyph_count, false, poems);
            }
        }
    }

    fn render(&self, pixels: &mut [u32], width: usize, height: usize, atlas: &Atlas) {
        pixels.fill(0);

        let cell_w = atlas.cell_w;
        let cell_h = atlas.cell_h;
        if cell_w == 0 || cell_h == 0 || self.rows == 0 || atlas.glyphs.is_empty() {
            return;
        }

        for (ci, col) in self.columns.iter().enumerate() {
            let is_poem = col.poem.is_some();
            let trail = col.trail.max(1) as f32;
            let start = (col.head - trail).ceil() as i64;
            let end = (col.head.floor() as i64).min(self.rows as i64 - 1);

            for r in start.max(0)..=end {
                let d = col.head - r as f32;
                if d < 0.0 || d >= trail {
                    continue;
                }
                let glyph_idx = col.glyphs[r as usize] as usize % atlas.glyphs.len();
                let glyph = &atlas.glyphs[glyph_idx];
                // Center each glyph in its cell: Chinese glyphs are wider than Latin ones.
                let advance = atlas
                    .advances
                    .get(glyph_idx)
                    .copied()
                    .unwrap_or(cell_w as f32);
                let origin_x =
                    (ci * cell_w) as i32 + ((cell_w as f32 - advance) * 0.5).round() as i32;
                let origin_y = (r as usize * cell_h) as i32;

                if d < 1.0 {
                    // Bright leading head of the drop.
                    let head_color = if is_poem {
                        (245, 255, 240)
                    } else {
                        (215, 255, 215)
                    };
                    draw_glyph(
                        pixels,
                        width,
                        height,
                        glyph,
                        origin_x,
                        origin_y,
                        head_color,
                        1.0,
                    );
                } else if is_poem {
                    // Poem columns have a brighter jade trail so the text reads well.
                    let fade = (1.0 - d / trail).powf(0.85);
                    let color = (
                        (140.0 * fade) as u8,
                        (255.0 * fade) as u8,
                        (190.0 * fade) as u8,
                    );
                    draw_glyph(pixels, width, height, glyph, origin_x, origin_y, color, 1.0);
                } else {
                    let fade = (1.0 - d / trail).powf(1.35);
                    let color = (
                        (20.0 * fade) as u8,
                        (255.0 * fade) as u8,
                        (95.0 * fade) as u8,
                    );
                    draw_glyph(pixels, width, height, glyph, origin_x, origin_y, color, 1.0);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Window + event loop
// ---------------------------------------------------------------------------

struct App {
    config: Config,
    window: Option<Arc<Window>>,
    context: Option<softbuffer::Context<Arc<Window>>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    font: Option<FontVec>,
    atlas: Option<Atlas>,
    matrix: Option<Matrix>,
    pixels: Vec<u32>,
    started: Instant,
    last_frame: Instant,
    next_frame: Instant,
    frame_interval: Duration,
    frames: u64,
}

impl App {
    fn new(config: Config) -> Self {
        let now = Instant::now();
        let frame_interval = Duration::from_secs_f32(1.0 / config.fps.max(1.0));
        let font = resolve_font(config.font.as_deref()).and_then(|path| match fs::read(&path) {
            Ok(data) => match FontVec::try_from_vec(data) {
                Ok(f) => {
                    eprintln!("Using font: {}", path.display());
                    Some(f)
                }
                Err(e) => {
                    eprintln!("Could not parse font {}: {e}", path.display());
                    None
                }
            },
            Err(e) => {
                eprintln!("Could not read font {}: {e}", path.display());
                None
            }
        });
        if font.is_none() {
            eprintln!("No usable font found; the screensaver cannot render.");
        }
        Self {
            config,
            window: None,
            context: None,
            surface: None,
            font,
            atlas: None,
            matrix: None,
            pixels: Vec::new(),
            started: now,
            last_frame: now,
            next_frame: now,
            frame_interval,
            frames: 0,
        }
    }

    fn rebuild_scene(&mut self, width: usize, height: usize) {
        let font = match &self.font {
            Some(f) => f,
            None => return,
        };
        // About 50 character rows on a 1080p screen, scaling with resolution.
        let font_px = (height as f32 / 55.0).clamp(10.0, 48.0);
        let atlas = match build_atlas(font, font_px) {
            Some(a) => a,
            None => return,
        };
        let cols = (width / atlas.cell_w).max(1);
        let rows = (height / atlas.cell_h).max(1);
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678);
        let poems: Vec<Vec<u16>> = POEMS
            .iter()
            .filter_map(|line| {
                line.chars()
                    .map(|c| atlas.index_of(c).map(|i| i as u16))
                    .collect::<Option<Vec<u16>>>()
            })
            .collect();
        self.matrix = Some(Matrix::new(
            cols,
            rows,
            atlas.glyphs.len().max(1),
            seed,
            poems,
        ));
        self.atlas = Some(atlas);
        self.pixels.resize(width * height, 0);
    }

    fn render_frame(&mut self, dt: f32, width: usize, height: usize) {
        if width == 0 || height == 0 {
            return;
        }
        if self.matrix.is_none() {
            self.rebuild_scene(width, height);
        }
        if let (Some(atlas), Some(matrix)) = (self.atlas.as_ref(), self.matrix.as_mut()) {
            matrix.update(dt);
            if self.pixels.len() != width * height {
                self.pixels.resize(width * height, 0);
            }
            matrix.render(&mut self.pixels, width, height, atlas);
        }
    }

    fn input_may_exit(&self) -> bool {
        self.started.elapsed().as_secs_f32() > 0.8
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let mut attrs = Window::default_attributes().with_title("Matrix Screensaver");
        if self.config.windowed {
            attrs = attrs.with_inner_size(LogicalSize::new(960.0, 600.0));
        } else {
            attrs = attrs
                .with_fullscreen(Some(Fullscreen::Borderless(None)))
                .with_window_level(WindowLevel::AlwaysOnTop);
        }

        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("Failed to create window: {e}");
                event_loop.exit();
                return;
            }
        };
        let _ = window.set_cursor_visible(false);

        let context = match softbuffer::Context::new(window.clone()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to create graphics context: {e}");
                event_loop.exit();
                return;
            }
        };
        let surface = match softbuffer::Surface::new(&context, window.clone()) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to create graphics surface: {e}");
                event_loop.exit();
                return;
            }
        };

        self.context = Some(context);
        self.surface = Some(surface);
        self.window = Some(window);
        self.started = Instant::now();
        self.last_frame = self.started;
        self.next_frame = self.started;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                // Rebuild the character grid on the next frame.
                self.matrix = None;
                self.atlas = None;
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed && self.input_may_exit() {
                    event_loop.exit();
                }
            }
            WindowEvent::MouseInput { state, .. } => {
                if state == ElementState::Pressed && self.input_may_exit() {
                    event_loop.exit();
                }
            }
            WindowEvent::CursorMoved { .. } => {
                if self.input_may_exit() {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                if now < self.next_frame {
                    return;
                }
                let dt = now
                    .duration_since(self.last_frame)
                    .as_secs_f32()
                    .clamp(0.0, 0.1);
                self.last_frame = now;
                self.next_frame = now + self.frame_interval;

                let window = match self.window.clone() {
                    Some(w) => w,
                    None => return,
                };
                let size = window.inner_size();
                if size.width == 0 || size.height == 0 {
                    return;
                }
                let (width, height) = (size.width as usize, size.height as usize);

                self.render_frame(dt, width, height);

                let Some(surface) = self.surface.as_mut() else {
                    return;
                };
                let (Some(w), Some(h)) = (
                    NonZeroU32::new(size.width),
                    NonZeroU32::new(size.height),
                ) else {
                    return;
                };
                if surface.resize(w, h).is_err() {
                    return;
                }
                if let Ok(mut buffer) = surface.buffer_mut() {
                    if buffer.len() >= self.pixels.len() {
                        buffer.copy_from_slice(&self.pixels);
                        if buffer.present().is_ok() {
                            self.frames += 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(duration) = self.config.duration {
            if self.started.elapsed().as_secs_f32() >= duration {
                eprintln!("Auto-exit after {duration} s ({} frames rendered)", self.frames);
                event_loop.exit();
                return;
            }
        }
        let now = Instant::now();
        let deadline = if self.next_frame > now {
            self.next_frame
        } else {
            now
        };
        event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn main() {
    let config = parse_args();
    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("Could not start the Wayland event loop: {e}");
            std::process::exit(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(config);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("Event loop error: {e}");
        std::process::exit(1);
    }
}
