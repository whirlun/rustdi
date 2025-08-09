use rust_di::{context, Component};
#[derive(Component, Clone)]
struct Fruit {
    name: String,
}

impl Fruit {
    fn get_name(&self) -> &str {
        self.name.as_str()
    }
}

#[derive(Component, Clone)]
struct FruitInfo {
    #[autowired]
    fruit: Fruit,
}

impl FruitInfo {
    fn fruit_name(&self) {
        println!("{}", self.fruit.get_name());
    }
}

#[derive(Component, Clone)]
struct FruitInfoWrapper {
    #[autowired]
    fruit: Fruit,
}

fn main() {
    let mut context = context![Fruit(name = "Apple".to_string()), FruitInfo(), FruitInfoWrapper()];
    let a = 0;
    {
        let a = 1;
        println!("{}", a);
    }
    println!("{}", a);
    context.get::<FruitInfoWrapper>().unwrap().fruit.get_name();
    //context.get::<FruitInfo>().unwrap().fruit_name();
}
