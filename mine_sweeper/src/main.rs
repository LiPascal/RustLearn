mod mine;
use crate::mine::Mine;
fn main() -> iced::Result {
    iced::run(Mine::update, Mine::view )
}
