use std::cmp::{max, min};
use macroquad::color::{Color};
use macroquad::window::{screen_height, screen_width};
use roxmltree::{Document, Node, NodeId};
use std::fs;
use std::io::Bytes;
use macroquad::shapes::draw_rectangle;
use crate::graphicslang::{DrawELement, GraphicDrawer};

//NOTE: this is ALWAYS between 0 and 255, I'm using an Percent to represent more than 256 states,
//this will never be encoded as an Percent
type Percent = u16;
type Pixel = i16;
type Size = (Pixel, Percent);
pub type LayoutElement = [u8; 2048];

trait AddSize{
    fn add(self, element: Self) -> Self;
    fn sub(self, element: Self) -> Self;
    fn double(self) -> Self;

    fn biggest(self, element: Self) -> Self;
    fn smallest(self, element: Self) -> Self;
    fn add_set(&mut self, element: Self);
    fn is_more(&mut self, element: Self) -> bool;
}

impl AddSize for Size {
    fn add(self, element: Self) -> Self {
        (self.0 + element.0, self.1 + element.1)
    }
    fn sub(self, element: Self) -> Self {
        (self.0 - element.0, (self.1 as i32 - element.1 as i32) as Percent)
    }

    fn double(self) -> Self {
        (self.0 *2, self.1 *2)
    }
    fn biggest(self, element: Self) -> Self {
       ( max(self.0, element.0), max( self.1 , element.1))
    }
    fn smallest(self, element: Self) -> Self {
        ( self.0, min( self.1 , element.1))
    }

    fn add_set(&mut self, element: Self) {
        *self = self.add(element);
    }

    fn is_more(&mut self, element: Self) -> bool {
        (if self.0 + element.0 > 0 { self.0 > element.0 } else {false}) || self.1 > 255
    }
}
struct Window {
    end_x_percent: Percent,
    end_y_percent: Percent,
    end_x_pixel: Pixel,
    end_y_pixel: Pixel,
    x_percent: Percent,
    y_percent: Percent,
    x_pixel: Pixel,
    y_pixel: Pixel,
    inset: Size,
    color: [u8; 4],
    border_color: [u8; 4],
    border_width: Pixel,
    border_radius: Pixel,
}

impl Window {
    pub fn simple(x: (Pixel, Percent), y: (Pixel, Percent), width: (Pixel, Percent), height: (Pixel, Percent), inset: Size, colors: &Attributes) -> Self {
        Self::new(
            x.1.checked_add(width.1).unwrap_or(x.1),
            y.1.checked_add(height.1).unwrap_or(y.1),
            x.0 + width.0,
            y.0 + height.0,
            x.1,
            y.1,
            x.0,
            y.0,
            inset,
            colors.color,
            colors.border_color,
            colors.border_width,
            colors.border_radius,
        )
    }

    pub fn new(
        end_x_percent: Percent,
        end_y_percent: Percent,
        end_x_pixel: Pixel,
        end_y_pixel: Pixel,
        x_percent: Percent,
        y_percent: Percent,
        x_pixel: Pixel,
        y_pixel: Pixel,
        inset: Size,
        color: [u8; 4],
        border_color: [u8; 4],
        border_width: Pixel,
        border_radius: Pixel,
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
            inset,
            color,
            border_color,
            border_width,
            border_radius
        }
    }

    pub fn width(&self) -> (Pixel, Percent) {
        (
            self.end_x_pixel - self.x_pixel,
            self.end_x_percent - self.x_percent,
        )
    }

    pub fn height(&self) -> (Pixel, Percent) {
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
            self.inset,
            self.color,
            self.border_color,
            self.border_width,
            self.border_radius,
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
    inset: (0, 0),
    border_color: [255,255,255,0],
    color: [255,255,255,0],
    border_width: 0,
    border_radius: 0,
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
    inset: (0, 0),
    border_color: [255,255,255,0],
    color: [255,255,255,0],
    border_width: 0,
    border_radius: 0,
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

            window.end_x_percent = Self::byte_lerp(x, ex, window.end_x_percent);
            window.end_y_percent = Self::byte_lerp(y, ey, window.end_y_percent);
            window.x_percent = Self::byte_lerp(x, ex, window.x_percent);
            window.y_percent = Self::byte_lerp(y, ey, window.y_percent);

            window.end_x_pixel += last.x_pixel;
            window.end_y_pixel += last.y_pixel;

            window.x_pixel += last.x_pixel;
            window.y_pixel += last.y_pixel;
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
        self.add_byte(window.x_percent.clamp(0,255) as u8);
        self.add_byte(window.y_percent.clamp(0,255) as u8);
        self.add_byte(window.end_x_percent.clamp(0,255) as u8);
        self.add_byte(window.end_y_percent.clamp(0,255) as u8);

        self.add_byte(window.x_pixel as u8);
        self.add_byte((window.x_pixel >> 8) as u8);

        self.add_byte(window.y_pixel as u8);
        self.add_byte((window.y_pixel >> 8) as u8);

        self.add_byte(window.end_x_pixel as u8);
        self.add_byte((window.end_x_pixel >> 8) as u8);

        self.add_byte(window.end_y_pixel as u8);
        self.add_byte((window.end_y_pixel >> 8) as u8);


        self.add_byte(window.inset.0 as u8);
        self.add_byte((window.inset.0 >> 8) as u8);

        self.add_byte(window.inset.1 as u8);

        self.add_byte(window.color[0]);
        self.add_byte(window.color[1]);
        self.add_byte(window.color[2]);
        self.add_byte(window.color[3]);
        self.add_byte(window.border_color[0]);
        self.add_byte(window.border_color[1]);
        self.add_byte(window.border_color[2]);
        self.add_byte(window.border_color[3]);

        self.add_byte(window.border_radius as u8);
        self.add_byte((window.border_radius >> 8) as u8);

        self.add_byte(window.border_width as u8);
        self.add_byte((window.border_width >> 8) as u8);
    }


    fn byte_lerp(a: Percent, b: Percent, t: Percent) -> Percent {
        let a = a as f32 / 255.;
        let b = b as f32 / 255.;
        let c = t as f32 / 255.;

        (Self::lerp(a, b, c) * 255.) as Percent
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

    fn of_divisor_get(div: usize, part: Pixel) -> u8 {
        if div == 0 {
            return 0;
        }
        ((255 / div) * part as usize) as u8
    }

    pub fn nested_loop(&mut self, node: Node) {
        let mut index: usize = 0;

        let children: Vec<Node> = node.children().filter(|node| node.is_element()).collect();

        let mut latest_x: Size = (0,0);
        let mut latest_y: Size = (0,0);
        let mut biggest_y: Size = (0,0);
        for child in children {
            let w = self.process_style(&mut latest_x, &mut latest_y, &mut biggest_y, &child);
            latest_x = (w.end_x_pixel,w.end_x_percent).biggest(latest_x);
            biggest_y = (w.end_y_pixel,w.end_y_percent).biggest(biggest_y);
            latest_y = (w.y_pixel,w.y_percent);
            let w_applied = self.push_window(w);
            self.add_window(&w_applied);

            if child.has_children() && !child.eq(&node) {
                println!("{:?}", child);
                self.nested_loop(child);
            }
            self.pop_window();
            index += 1;
        }
    }

    fn attributes_of(&self, node: &Node, as_n: Option<&Node>) -> Attributes {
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
                return self.attributes_of(parent, as_n);
            }
            return self.attributes_of(parent, Some(node));
        }
        Attributes::default()
    }

    fn process_style(
        &mut self,
        latest_x: &mut Size,
        latest_y: &mut Size,
        biggest_y: &mut Size,
        node: &Node,
    ) -> Window {
        let attributes = &self.attributes_of(node, None);
        let parent_window = self.windows.last().unwrap_or(&ROOT_WINDOW);

        RealAttributes::new(
            attributes,
            parent_window,
            latest_x,
            latest_y,
            biggest_y,
        ).window()
    }
}


struct RealAttributes<'a> {
    attributes: &'a Attributes,
    width: Size,
    height: Size,
    x: Size,
    y: Size,
    inset: Size,
    latest_x: Size,
    latest_y: Size,
}
//so attributes is like "this is what i want", and real attributes is "this is the best i got"
impl RealAttributes<'_> {
    pub fn new<'a>(
        attributes: &'a Attributes,
        parent_window: &'a Window,
        latest_x: &'a mut (i16, u16),
        latest_y: &'a mut (i16, u16),
        biggest_y: &'a mut (i16, u16),
    ) -> RealAttributes<'a>{

        let width = attributes.width;
        let height = attributes.height;

        let x = (parent_window.x_pixel, parent_window.x_percent);
        let mut y = (parent_window.y_pixel, parent_window.y_percent);

        let end =  (parent_window.end_x_pixel, parent_window.end_x_percent);

        let overflow = latest_x.add(width).is_more(end);
        if overflow {
            *latest_x = x;
            *latest_y = *biggest_y;

            y = *latest_y;
        }

        RealAttributes{
            attributes,
            width,
            height,
            x: x.add(attributes.x_offset),
            y: attributes.y_offset,
            inset: attributes.inset.add(parent_window.inset),
            latest_x: *latest_x,
            latest_y: *latest_y,
        }
    }

    pub fn window(&self) -> Window {
        let x = self.x.add(self.latest_x);
        let y = self.y.add(self.latest_y);

        Window::simple(
            x,
            y,
            self.width,
            self.height,
            self.inset,
            self.attributes,
        )

    }
}

#[derive(Debug)]
struct Attributes {
    x_offset: (Pixel, Percent),
    y_offset: (Pixel, Percent),
    inset: (Pixel, Percent),
    width: (Pixel, Percent),
    height: (Pixel, Percent),
    color: [u8; 4],
    border_color: [u8; 4],
    border_radius: Pixel,
    border_width: Pixel,
    
}

const NONE: &str = "";

const CHARS: [char; 16] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F'];

impl Attributes {

    pub fn clone(&self) -> Self{
        Self{
            x_offset: self.x_offset,
            y_offset: self.y_offset,
            inset: self.inset,
            width: self.width,
            height: self.height,
            color: self.color,
            border_color: self.border_color,
            border_radius: self.border_radius,
            border_width: self.border_width,
        }
    }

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




    fn p_size(str: &str) -> (Pixel, Percent){
        let mut pixel = 0;
        let mut percent = 0;

        let mut test = str;
        let mut pixel_test = "0";
        let mut pixel_neg = false;

        if str.contains("+"){
            let split = str.split_at(str.find("+").unwrap());

            test = split.0;
            pixel_test = &split.1.trim_start_matches("+"); }
        if str.contains("-"){
            pixel_neg = true;
            let split = str.split_at(str.find("-").unwrap());
            test = split.0;
            pixel_test = &split.1.trim_start_matches("-");
        }

        percent = (Self::p_number(test) as f32 * 2.56) as Percent;
        pixel = Self::p_number(pixel_test) * if pixel_neg { -1 } else { 1 };

        (pixel, percent)
    }

    fn p_number(str: &str) -> Pixel {
        let mut str = str.trim();
        if str == "auto" || str == "null"{
            return 256;
        }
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

        let mut r: Pixel = 0;
        let mut p: Percent = 10u16.pow(str.len() as u32 - 1);
        for c in str.chars() {
            if let Some(v) = CHARS.iter().position(|pc| *pc == c) {
                r += (v as Percent * p) as Pixel;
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
        out.x_offset = Self::try_get(node, "x-offset", |a| Self::p_size(a));
        out.y_offset = Self::try_get(node, "y-offset", |a| Self::p_size(a));

        out.width = Self::try_get(node, "width", |a| Self::p_size(a));
        out.height = Self::try_get(node, "height", |a| Self::p_size(a));

        out.color = Self::try_get(node, "color", |a| Self::p_color(a));
        out.border_color = Self::try_get(node, "border-color", |a| Self::p_color(a));

        out.border_radius = Self::try_get(node, "border-radius", |a| Self::p_number(a));
        out.border_width = Self::try_get(node, "border-thickness", |a| Self::p_number(a));

        out.inset = Self::try_get(node, "inset", |a| Self::p_size(a));

        out
    }

    pub fn default() -> Attributes {
        println!("default called!");
        Attributes {
            width: (25, 0),
            height: (25, 0),
            color: Self::p_color("#FF00FFFF"),
            border_color: Self::p_color("#00FF00FF"),
            border_width: 5,
            border_radius: 5,
            inset: (0,0),
            x_offset: (0, 0),
            y_offset: (0, 0),
        }
    }
}

fn pixel_objective(bytes: &[u8], offset: usize) -> Pixel{
    i16::from_le_bytes([bytes[offset], bytes[offset+1]])
}
fn color_objective(bytes: &[u8], color: usize) -> Color{
    Color::from_rgba(bytes[color], bytes[color+1], bytes[color+2], bytes[color+3])
}

fn inset_objective(bytes: &[u8], inset: usize, screen_value: f32) -> f32{
    calc_objective(bytes, inset + 2, inset, screen_value)
}

fn calc_objective(bytes: &[u8], percent: usize, offset: usize, screen_value: f32) -> f32 {
    let total_pixel = ((bytes[percent] as f32 / 255.) * screen_value) as Pixel;

    (total_pixel + i16::from_le_bytes([bytes[offset], bytes[offset+1]])) as f32
}
pub fn draw(el: LayoutElement, drawer: &mut GraphicDrawer, default: &DrawELement) {
    for i in 0..el[0] {
        let i = (i as usize * 27) + 513;
        let bytes = &el[i..i + 27];

        let mw = inset_objective(bytes, 12, screen_width());
        let mh = inset_objective(bytes, 12, screen_height());

        let x = calc_objective(bytes, 0, 4, screen_width()) + mw;
        let w = calc_objective(bytes, 2, 8, screen_width()) - (x + mw);
        let y = calc_objective(bytes, 1, 6, screen_height()) + mh;
        let h = calc_objective(bytes, 3, 10, screen_height()) - (y + mh);
        let std_atr = GraphicDrawer::attributes(
            x,
            y,
            w,
            h,
            color_objective(bytes, 15),
            color_objective(bytes, 19),
            pixel_objective(bytes, 23) as f32,
            pixel_objective(bytes, 25) as f32,
        );

        if w > 10.0 && h > 10.0 {
            drawer.draw_element(*default, std_atr);
        } else if w > 0.0 && h > 0.0  {
            draw_rectangle(x,y,w,h,macroquad::color::WHITE);
        }
    }
}
