use iced::{
    Alignment::Center,
    Element,
    widget::{Checkbox, Column, Text, mouse_area, row, text},
};
use rand::Rng;

pub struct Mine {
    height: usize,
    width: usize,
    map: Vec<Vec<i32>>,
    status: Vec<Vec<i32>>,
}

impl Default for Mine {
    fn default() -> Self {
        let x: usize = 48;
        let y: usize = 32;
        let n: i32 = 200;
        let mut map = vec![vec![0; x]; y];
        let mut status = vec![vec![0; x]; y];
        let mut rng = rand::rng();
        for _ in 0..n {
            let x0 = (rng.next_u32() as usize) % x;
            let y0 = (rng.next_u32() as usize) % y;
            if map[y0][x0] == 1 {
                continue;
            }
            map[y0][x0] = 1;
        }
        for y0 in 0..y {
            for x0 in 0..x {
                status[y0][x0] = 2;
            }
        }
        Mine {
            width: x,
            height: y,
            map: map,
            status: status,
        }
    }
}

impl Mine {
    pub fn view(&self) -> Column<'_, Message> {
        let mut col = Vec::new();
        for y in 0..self.height {
            let mut rs: Vec<Element<Message>> = Vec::new();
            for x in 0..self.width {
                if self.status[y][x] > 0 {
                    let rect = Checkbox::new(self.status[y][x] == 1).size(25);

                    let a = Element::new(
                        mouse_area(rect)
                            .on_press(Message {
                                x: x,
                                y: y,
                                is_right: false,
                            })
                            .on_right_press(Message {
                                x: x,
                                y: y,
                                is_right: true,
                            }),
                    );
                    rs.push(a);
                } else {
                    if self.map[y][x] == 1 {
                        let a = Element::new(text("X").align_x(Center).width(25));
                        rs.push(a);
                    } else {
                        let num = self.get_mine_num_of_neighbor(x, y);
                        let txt: Text;
                        if num > 0 {
                            txt = Text::new(num).align_x(Center).width(25);
                        } else {
                            txt = Text::new("").align_x(Center).width(25);
                        }

                        rs.push(Element::new(txt));
                    }
                }
            }
            col.push(row(rs).into());
        }
        Column::from_vec(col.into())
    }

    pub fn update(&mut self, message: Message) {
        if message.is_right {
            if self.status[message.y][message.x] == 1 {
                self.status[message.y][message.x] = 2;
            } else {
                self.status[message.y][message.x] = 1;
            }
        } else {
            self.open(message.x, message.y);
        }
    }

    fn get_mine_num_of_neighbor(&self, x: usize, y: usize) -> i32 {
        self.get_neighbor(x, y)
            .iter()
            .map(|t| self.map[t.1][t.0])
            .sum()
    }

    fn open(&mut self, x: usize, y: usize) {
        if self.status[y][x] != 2 {
            return;
        }
        self.status[y][x] = 0;
        let n = self.get_mine_num_of_neighbor(x, y);
        if self.map[y][x] == 1 {
            for y0 in 0..self.height {
                for x0 in 0..self.width {
                    if self.map[y0][x0] == 1 {
                        self.status[y0][x0] = 0;
                    }
                }
            }
            return;
        }
        if n == 0 {
            for p in self.get_neighbor(x, y) {
                self.open(p.0, p.1);
            }
        }
    }

    fn get_neighbor(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut neighbor: Vec<(usize, usize)> = Vec::new();
        if x > 0 {
            neighbor.push((x - 1, y));
            if y > 0 {
                neighbor.push((x - 1, y - 1));
            }
            if y + 1 < self.height {
                neighbor.push((x - 1, y + 1));
            }
        }
        if x + 1 < self.width {
            neighbor.push((x + 1, y));
            if y > 0 {
                neighbor.push((x + 1, y - 1));
            }
            if y + 1 < self.height {
                neighbor.push((x + 1, y + 1));
            }
        }
        if y > 0 {
            neighbor.push((x, y - 1));
        }
        if y + 1 < self.height {
            neighbor.push((x, y + 1));
        }
        neighbor
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Message {
    x: usize,
    y: usize,
    is_right: bool,
}
