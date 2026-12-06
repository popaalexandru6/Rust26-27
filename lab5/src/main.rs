use serde_derive::Deserialize;
use std::fs;

//P1 P3
#[derive(Debug, Deserialize, Clone)]
struct Student {
    name: String,
    phone: String,
    age: u32,
}

// P2 
struct Canvas {
    pixels: [[char; 100]; 55],
}

impl Canvas {
    fn new() -> Canvas {
        Canvas {
            pixels: [[' '; 100]; 55],
        }
    }

    fn set_pixel(&mut self, x: usize, y: usize, value: u8) {
        if y < 55 && x < 100 {
            self.pixels[y][x] = value as char;
        }
    }

    fn print(&self) {
        for row in &self.pixels {
            for &ch in row {
                print!("{}", ch);
            }
            println!();
        }
    }
}

fn p1() {
    let content = fs::read_to_string("students.txt")
        .expect("error"); 

    let mut oldest: Option<Student> = None;
    let mut youngest: Option<Student> = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut parts = line.split(',');
        let name = parts.next().unwrap().to_string();
        let phone = parts.next().unwrap().to_string();
        let age: u32 = parts.next().unwrap().parse().unwrap();

        let student = Student { name, phone, age };

        if oldest.is_none() || student.age > oldest.as_ref().unwrap().age {
            oldest = Some(student.clone());
        }
        if youngest.is_none() || student.age < youngest.as_ref().unwrap().age {
            youngest = Some(student);
        }
    }

    if let Some(s) = oldest {
        println!("oldest: {} ({} ani, tel: {})", s.name, s.age, s.phone);
    }
    if let Some(s) = youngest {
        println!("youngest: {} ({} ani, tel: {})", s.name, s.age, s.phone);
    }
    println!();
}

fn p2() {
    println!("CANVAS");
    
    let mut canvas = Canvas::new();

    canvas.set_pixel(10, 5, b'#');

    canvas.set_pixel(11, 5, b'X');

    
    for x in 5..25 {
        canvas.set_pixel(x, 10, b'-');
    }
    canvas.print();
    println!();
}

fn p3() {
    let content = fs::read_to_string("students.jsonl")
        .expect("error");

    let mut oldest: Option<Student> = None;
    let mut youngest: Option<Student> = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let student: Student = serde_json::from_str(line)
            .expect("error");

        if oldest.is_none() || student.age > oldest.as_ref().unwrap().age {
            oldest = Some(student.clone());
        }
        if youngest.is_none() || student.age < youngest.as_ref().unwrap().age {
            youngest = Some(student);
        }
    }

    if let Some(s) = oldest {
        println!("Oldest (JSONL): {:?}", s);
    }
    if let Some(s) = youngest {
        println!("Youngest (JSONL): {:?}", s);
    }
}

fn main() {
    p1();
    p2();
    p3();
}