use colored::Colorize;
use macroquad::color::WHITE;
use macroquad::input::KeyCode::R;
use macroquad::shapes::draw_rectangle;
use macroquad::window::{screen_height, screen_width};
use roxmltree::{Document, Node};
use std::fs;
use std::thread::yield_now;

pub type LayoutElement = [u8; 2048];

struct Window {
    end_x_percent: u8,
    end_y_percent: u8,
    end_x_pixel: i16,
    end_y_pixel: i16,
    x_percent: u8,
    y_percent: u8,
    x_pixel: i16,
    y_pixel: i16,
}

impl Window {
    pub fn simple(x: (i16, u8), y: (i16, u8), width: (i16, u8), height: (i16, u8)) -> Self {
        Self::new(
            x.1 + width.1,
            y.1 + height.1,
            x.0 + width.0,
            y.0 + height.0,
            x.1,
            y.1,
            x.0,
            y.0,
        )
    }

    pub fn new(
        end_x_percent: u8,
        end_y_percent: u8,
        end_x_pixel: i16,
        end_y_pixel: i16,
        x_percent: u8,
        y_percent: u8,
        x_pixel: i16,
        y_pixel: i16,
    ) -> Window {
        Window {
            end_x_percent,
            end_y_percent,
            end_x_pixel,
            end_y_pixel,
            x_percent,
            y_percent,
            x_pixel,
            y_pixel,
        }
    }

    pub fn width(&self) -> (i16, u8) {
        (
            self.end_x_pixel - self.x_pixel,
            self.end_x_percent - self.x_percent,
        )
    }

    pub fn height(&self) -> (i16, u8) {
        (
            self.end_y_pixel - self.y_pixel,
            self.end_y_percent - self.y_percent,
        )
    }

    pub fn clone(&self) -> Window {
        Window::new(
            self.end_x_percent,
            self.end_y_percent,
            self.end_x_pixel,
            self.end_y_pixel,
            self.x_percent,
            self.y_percent,
            self.x_pixel,
            self.y_pixel,
        )
    }
}

const NULL_WINDOW: Window = Window {
    end_x_percent: 0,
    end_y_percent: 0,
    end_x_pixel: 0,
    end_y_pixel: 0,
    x_percent: 0,
    y_percent: 0,
    x_pixel: 0,
    y_pixel: 0,
};

const ROOT_WINDOW: Window = Window {
    end_x_percent: 255,
    end_y_percent: 255,
    end_x_pixel: 0,
    end_y_pixel: 0,
    x_percent: 0,
    y_percent: 0,
    x_pixel: 0,
    y_pixel: 0,
};

pub struct LayoutParser {
    pub output: LayoutElement,
    index: usize,
    windows: Vec<Window>,
}
impl LayoutParser {
    pub fn new() -> LayoutParser {
        LayoutParser {
            output: [0; 2048],
            index: 0,
            windows: vec![ROOT_WINDOW],
        }
    }

    fn push_window(&mut self, mut window: Window) -> Window {
        if !self.windows.is_empty() {
            let last = self.windows.last().unwrap();

            let x = last.x_percent;
            let y = last.y_percent;

            let ex = last.end_x_percent;
            let ey = last.end_y_percent;

            let width = last.end_x_pixel - last.x_pixel;
            let height = last.end_y_pixel - last.y_pixel;

            let cw = Self::byte_mul(width, x);
            let ch = Self::byte_mul(height, y);

            window.end_x_percent = Self::byte_lerp(x, ex, window.end_x_percent);
            window.end_y_percent = Self::byte_lerp(y, ey, window.end_y_percent);
            window.x_percent = Self::byte_lerp(x, ex, window.x_percent);
            window.y_percent = Self::byte_lerp(y, ey, window.y_percent);

            window.end_x_pixel += last.x_pixel + cw;
            window.end_y_pixel += last.y_pixel + ch;

            window.x_pixel += last.x_pixel + cw;
            window.y_pixel += last.y_pixel + ch;
        }
        self.windows.push(window.clone());
        window
    }

    fn pop_window(&mut self) {
        if !self.windows.is_empty() {
            self.windows.pop();
        }
    }

    pub fn add_byte(&mut self, byte: u8) {
        if self.index >= self.output.len() {
            return;
        }
        self.output[self.index] = byte;
        self.index += 1;
    }

    fn add_window(&mut self, window: &Window) {
        self.output[0] += 1;
        self.add_byte(window.x_percent);
        self.add_byte(window.y_percent);
        self.add_byte(window.end_x_percent);
        self.add_byte(window.end_y_percent);

        self.add_byte(window.x_pixel as u8);
        self.add_byte((window.x_pixel >> 8) as u8);

        self.add_byte(window.y_pixel as u8);
        self.add_byte((window.y_pixel >> 8) as u8);

        self.add_byte(window.end_x_pixel as u8);
        self.add_byte((window.end_x_pixel >> 8) as u8);

        self.add_byte(window.end_y_pixel as u8);
        self.add_byte((window.end_y_pixel >> 8) as u8);
    }

    fn byte_mul(a: i16, b: u8) -> i16 {
        (a as f32 * (b as f32 / 255.0)) as i16
    }

    fn byte_flip(a: u8) -> u8{
        255 - a
    }

    fn byte_lerp(a: u8, b: u8, t: u8) -> u8 {
        let a = a as f32 / 255.;
        let b = b as f32 / 255.;
        let c = t as f32 / 255.;

        (Self::lerp(a, b, c) * 255.) as u8
    }

    fn lerp(a: f32, b: f32, t: f32) -> f32 {
        a + (b - a) * t
    }

    pub fn parse_layout(&mut self, input: &str) {
        let doc = Document::parse(input);
        if let Err(_) = doc {
            return;
        }
        let doc = doc.unwrap();
        self.index = 513;
        self.nested_loop(doc.root_element());
    }

    fn of_divisor_get(div: usize, part: i16) -> u8 {
        if div == 0 {
            return 0;
        }
        ((255 / div) * part as usize) as u8
    }

    pub fn nested_loop(&mut self, node: Node) {
        let mut index: i16 = 0;

        let children: Vec<Node> = node.children().filter(|node| node.is_element()).collect();

        let child_count = children.len();

        let mut w_applied: Window = NULL_WINDOW;
        for child in children {
            //todo: make this be applied based on CSS (make a new method for it too to generate a Window instance ofcourse)
            //let w = Window::new(x.checked_add((100 / child_count) as u8).unwrap_or(x), 235, 0, 0, x.checked_sub((100 / child_count) as u8).unwrap_or(x), 20, 0, 0);
            let w = self.process_style(&w_applied, child_count, index, &child);
            w_applied = self.push_window(w);

            self.add_window(&w_applied);
            if child.has_children() && !child.eq(&node) {
                println!("{:?}", child);
                self.nested_loop(child);
            }
            self.pop_window();
            index += 1;
        }
    }

    fn attributes_of(node: &Node, as_n: Option<&Node>) -> Attributes {
        if let Some(path) = node.attribute("attributes") {
            if let Ok(file) = fs::read_to_string(path) {
                if let Ok(document) = Document::parse(&file) {
                    if let Some(n) = as_n {
                        return Attributes::from_xml(&document, n);
                    }
                    return Attributes::from_xml(&document, node);
                }
            }
        } else if let Some(parent) = &node.parent() {
            if let Some(_) = as_n {
                return Self::attributes_of(parent, as_n);
            }
            return Self::attributes_of(parent, Some(node));
        }
        Attributes::default()
    }

    fn add_size(a: (i16, u8), b: (i16, u8)) -> (i16, u8){
        (
            a.0 + b.0,
            a.1 + b.1,
            )
    }

    fn process_style(
        &self,
        last_window: &Window,
        child_count: usize,
        index: i16,
        node: &Node,
    ) -> Window {
        let attributes = Self::attributes_of(node, None);
        //let parent_attributes = Self::attributes_of(&node.parent().unwrap_or(*node));

        let equal = Self::of_divisor_get(child_count, index);
        let last_x = (last_window.x_pixel + last_window.width().0, last_window.x_percent + last_window.width().1);
        let last_y = (last_window.y_pixel + last_window.height().0, last_window.y_percent + last_window.height().1);

        let mut out_x = last_x;
        let mut out_y = last_y;

        println!("COMPILE MARGIN: {:?}", attributes.margin);
        out_x = Self::add_size(out_x, attributes.margin);

        Window::simple(out_x, (0,0), attributes.width, attributes.height)
    }
}

struct Attributes {
    align_horizontal: u8,
    align_vertical: u8,
    placement: u8,
    margin: (i16, u8),
    spacing: u8,
    width: (i16, u8),
    height: (i16, u8),
    color: [u8; 4],
    border_color: [u8; 4],
    border_radius: i16,
    border_width: i16,
}

const NONE: &str = "";

const CHARS: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
];

impl Attributes {
    fn hex_to_byte(str: &str) -> u8 {
        let str = &*str.to_uppercase();

        let mut r: u8 = 0;
        let mut p: u8 = 16;

        for c in str.chars() {
            if let Some(v) = CHARS.iter().position(|pc| *pc == c) {
                r += v as u8 * p;
            }
            p /= 16;
        }

        r + if str.len() == 1 { r/16 } else { 0 }
    }

    fn p_spacing(str: &str) -> u8 {
        match str {
            "auto" => 0,
            "between" => 1,
            "around" => 2,
            "simple" => 3,
            _ => 0
        }
    }

    fn p_size(str: &str) -> (i16, u8){
        let mut pixel: i16 = 0;
        let mut percent: u8 = 0;

        let mut test = str;
        let mut pixel_test = "0";
        let mut pixel_neg = false;

        if str.contains("+"){
            let split = str.split_at(str.find("+").unwrap());

            test = split.0;
            pixel_test = &split.1.trim_start_matches("+");
            println!("({},{})",split.0,pixel_test);
        }
        if str.contains("-"){
            pixel_neg = true;
            let split = str.split_at(str.find("-").unwrap());
            test = split.0;
            pixel_test = &split.1.trim_start_matches("-");
        }

        percent = Self::p_number(test) as u8;
        pixel = Self::p_number(pixel_test) * if pixel_neg { -1 } else { 1 };

        (pixel, percent)
    }

    fn p_number(mut str: &str) -> i16 {
        let mut negative = false;
        if let Some(f) = str.chars().nth(0){
            if f == '-' {
                negative = true;
                str = &str[1..str.len()];
            }
        } else {
            println!("failed to parse number");
            return 0;
        }
        if str.is_empty() {
            println!("empty string {str}");
            return 0;
        }
        let str = str.trim();
        let mut r: i16 = 0;
        let mut p: u16 = 10u16.pow(str.len() as u32 - 1);
        for c in str.chars() {
            if let Some(v) = CHARS.iter().position(|pc| *pc == c) {
                r += (v as u16 * p) as i16;
            }
            p /= 10;
        }
        r * if negative {-1} else {1}
    }

    fn p_color(str: &str) -> [u8; 4] {
        let mut out = [0,0,0,255];
        if let Some(t) = str.chars().nth(0) {
            if t != '#' || (str.len() != 9 && str.len() != 7 && str.len() != 5 && str.len() != 4) {
                return out;
            }
            let str = &str[1..str.len()];
            let part_size = if str.len() < 6 { 1 } else { 2 };
            let parts = str.len() / part_size;

            for i in 0..parts {
                out[i] = Self::hex_to_byte(&str[i*part_size..i*part_size+part_size]);
            }
        }
        out
    }

    fn p_placement(str: &str) -> u8 {
        match str {
            "lr" => 0,
            "rl" => 1,
            "du" => 2,
            "ud" => 3,
            _ => 0,
        }
    }

    fn p_align(str: &str) -> u8 {
        match str {
            "center" => 0,
            "start" => 1,
            "end" => 2,
            _ => 1,
        }
    }

    fn try_get<T: std::fmt::Debug>(node: &Node, test: &str, predicate: impl Fn(&str) -> T) -> T {
        println!("tried to get {test}");
        let out = if let Some(a) = node.attribute(test) {
            println!("{test} = {a:?}");
            predicate(a)
        } else {
            println!("{test} = nothing?");
            predicate(NONE)
        };
        println!("{test} = {out:?}");
        out
    }

    pub fn from_xml(doc: &Document, focus: &Node) -> Attributes {
        println!("focus {:?}", focus);

        let a: Vec<Node> = doc
            .root_element()
            .children()
            .filter(|node| node.has_tag_name(focus.tag_name()))
            .collect();
        let mut out = Self::default();
        if a.is_empty() {
            return out;
        }
        println!("ignore default!");
        let node = a.first().unwrap();

        out.align_horizontal = Self::try_get(node, "align-horizontal", |a| Self::p_align(a));
        out.align_vertical = Self::try_get(node, "align-vertical", |a| Self::p_align(a));

        out.placement = Self::try_get(node, "placement", |a| Self::p_placement(a));

        out.spacing = Self::try_get(node, "spacing", |a| Self::p_spacing(a));

        out.width = Self::try_get(node, "width", |a| Self::p_size(a));
        out.height = Self::try_get(node, "height", |a| Self::p_size(a));

        out.color = Self::try_get(node, "color", |a| Self::p_color(a));
        out.border_color = Self::try_get(node, "border-color", |a| Self::p_color(a));

        out.border_radius = Self::try_get(node, "border-radius", |a| Self::p_number(a));
        out.border_width = Self::try_get(node, "border-thickness", |a| Self::p_number(a));

        out.margin = Self::try_get(node, "margin", |a| Self::p_size(a));

        out
    }

    pub fn default() -> Attributes {
        println!("default called!");
        Attributes {
            align_horizontal: Self::p_align(NONE),
            align_vertical: Self::p_align(NONE),
            placement: Self::p_placement(NONE),
            spacing: Self::p_spacing(NONE),
            width: (25, 0),
            height: (25, 0),
            color: Self::p_color("#FF00FFFF"),
            border_color: Self::p_color("#00FF00FF"),
            border_width: 5,
            border_radius: 5,
            margin: (0,0),
        }
    }
}

fn calc_objective(bytes: &[u8], percent: usize, offset: usize, screen_value: f32) -> f32 {
    (((bytes[percent] as f32 / 255.) * screen_value) as i16
        + ((bytes[offset] as i16 + (bytes[offset + 1] as i16) << 8) / 255)) as f32
}
pub fn draw(el: LayoutElement) {
    for i in 0..el[0] {
        let i = (i as usize * 12) + 513;
        let bytes = &el[i..i + 12];

        let x = calc_objective(bytes, 0, 4, screen_width());
        let w = calc_objective(bytes, 2, 8, screen_width()) - x;
        let y = calc_objective(bytes, 1, 6, screen_height());
        let h = calc_objective(bytes, 3, 10, screen_height()) - y;
        draw_rectangle(x, y, w, h, WHITE.with_alpha(0.5));
    }
}
