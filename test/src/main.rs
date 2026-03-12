mod concurrence;
mod datatype;
mod err;
mod iterator;
mod lifetime;
mod operator;
mod ownership;
mod smartpointers;
mod string;
mod variant;
/*
mod自己的文件
如果是文件夹先mod文件夹
mod utils; // 先声明文件夹
use utils::helper::some_function; // 然后使用里面的文件
这时你需要在utils文件夹中创建一个mod.rs文件
告诉Rust这个文件夹里有什么。
*/
//emm听说早在之前就建议弃用了
//现在的方式是，基本上就是把mod.rs改成文件夹的名字
//比如utils.rs，然后移动到上一级目录，即src下作为模块入口
//当然本身模块也是可以写实现的，虽然不建议
//这样代码的导入语句也不用改
//当然，二选一，要不然编译器会报错
mod utils;

use std::fmt;
use utils::helper::helper;

//如果不写就要写utils::helper::helper();
//当然像std::fmt那样use子模块也行
//也就是utils::helper
//这样后面用的时候要用helper::helper

#[derive(Debug)]
/*
#[derive(Debug, Default)]
这个适用于所有字段已经都实现了Default
可以自动生成默认值
*/
struct User {
    username: String,
    email: String,
    active: bool,
}
impl Default for User {
    fn default() -> Self {
        User {
            username: ("administator").to_string(),
            email: ("xxx@xxx.com").to_string(),
            active: (true),
        }
    }
}
impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "username: {}, email: {}, active: {}",
            self.username, self.email, self.active
        )
    }
}

fn main() {
    helper();
    let a: i32 = 12;
    println!("{}", a);
    let a: i128 = 5;
    println!("{}", fact(a));
    let mut t: i128 = a;
    let mut factor: i128 = 1;
    loop {
        if t == 1 {
            break;
        }
        factor *= t;
        t -= 1;
    }
    println!("{}", factor);
    let mut factor: i128 = 1;
    for number in 1..a + 1 {
        factor *= number;
    }
    println!("{}", factor);
    /*
    while condition {
     ...
    }
    */
    // Ownership
    let s1: String = String::from("hello");
    let s2: String = s1;
    /*
    println!("{}", s1);
    borrow of moved value: `s1`
    value borrowed here after move
    */
    let len = calculate_length(&s2);
    println!("Len of '{}' is {}.", s2, len);
    let user1 = User::default();
    println!("{:?}", user1);
    /*
    "{}"没法输出结构体
    因为需要实现Display特性，用于用户友好的输出
    "{:?}"使用Debug特性，用于开发者查看详细信息
    但自定义的类型(结构体，枚举)的话需要#[derive(Debug)]
    并且要在声明的上方一行
    内置类型不用，比如vec![]
    */
    println!("{}", user1);
    let user1: User = User {
        username: ("awa".to_string()),
        email: ("111@222.com".to_string()),
        active: (false), //四了喵
    };
    /*
    Rust中
    &str是字符串切片
    尤其是&'static str是字符串字面量的类型
    这种类型像是一个指向字符串数据的只读视图
    数据通常存储在程序的二进制文件中，不能修改
    String是可变可增长的字符串类型，存在堆，可动态修改
    所以刚才s1要用let s1 = String::from("hello");
    */
    println!("{}", user1);

    //Enums 枚举类型
    #[derive(Debug)]
    enum IpAddrKind {
        V4,
        V6,
    }
    let four: IpAddrKind = IpAddrKind::V4;
    let six: IpAddrKind = IpAddrKind::V6;
    println!("{:?},{:?}", four, six);
    /*
    枚举的每个变体（Variant）都可以关联不同类型的数据
    这使得枚举更加灵活和强大
    */
    enum IpAddr {
        V4(u8, u8, u8, u8),
        V6(String),
    }
    let home: IpAddr = IpAddr::V4(127, 0, 0, 1);
    let loopback: IpAddr = IpAddr::V6(String::from("::1"));
    let print_ip = |ip: IpAddr| {
        match ip {
            IpAddr::V4(a, b, c, d) => println!("IPv4 address: {}.{}.{}.{}", a, b, c, d),
            IpAddr::V6(addr) => println!("IPv6 address: {}", addr),
        };
    }; //也可以省略这个外头大括号的代码块，反正后面紧跟一个语句就是了
    print_ip(home);
    print_ip(loopback);
    /*
    好，这里面一堆新东西
    match是switch，然后选项中用逗号，具体语法还不知道，大概是这样
    然后|xxx|xxx是匿名函数，后面接着个表达式，可以复制给print_ip
    ||中放参数, 然后还有move所有权什么的，我还不懂
    */

    /*
    Option 枚举
    Option 是 Rust 标准库中定义的一个非常有用的枚举
    用于表示一个值可能存在或不存在的情况
    定义 :
    enum Option<T> { Some(T), None, }
    Option<T> 有两个变体 some(T) 标识存在一个类型为T的值
    None表示值不存在
    */
    let some_number: Option<i32> = Some(5);
    // let some_string: Option<String> = Some(String::from("a string"));
    let absent_number: Option<i32> = None;
    if let Some(num) = some_number {
        println!("The number is {}", num);
    }
    if let None = absent_number {
        println!("The number is absent.");
    }

    /*
    错误处理
    主要两种 Result<T,E> Option<T>
    enum Result<T, E> {
        Ok(T),
        Err(E),
    }
    */
    let divide = |a: i32, b: i32| -> Result<i32, String> {
        if b == 0 {
            Err(String::from("Division by zero"))
        } else {
            Ok(a / b)
        }
    };
    match divide(10, 2) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
    match divide(10, 0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
    //然后新看到一个东西，关于错误处理的，
    // fn process() -> Result<i32, String> {
    //     let val = divide(10, 0)?;
    //     Ok(val as i32)
    // }
    //?语法如果说divide返回一个Err，那么process直接返回该Err

    //Option
    let get_element = |index: usize, vec: &Vec<i32>| -> Option<i32> {
        if index < vec.len() {
            Some(vec[index])
        } else {
            None
        }
    };
    let numbers = vec![10, 20, 30, 40, 50];
    match get_element(2, &numbers) {
        Some(value) => println!("Found: {}", value),
        None => println!("Out of range"),
    }
    match get_element(10, &numbers) {
        Some(value) => println!("Found: {}", value),
        None => println!("Out of range"),
    }
    //or:
    if let Some(value) = get_element(1, &numbers) {
        println!("Found: {}", value);
    }
    if let Some(value) = get_element(10, &numbers) {
        println!("Found: {}", value);
    }
    //if let result也能用，就是说也是会返回错误的
    //但用if let只能获得其中一者

    operator::operator();
    //或者use operator::operator;
    //这样就不用打命名空间（不知道rust里面叫不叫这个）了
    datatype::datatype();
    variant::variant();
    string::string();
    ownership::ownership();
    lifetime::lifetime();
    smartpointers::smartpointers();
    iterator::iterator();
    err::err();
    concurrence::concurrence();
}
fn fact(a: i128) -> i128 {
    if a == 1 { 1 } else { a * fact(a - 1) }
    /*
    Rust中，函数最后一个表达式(如果是if else也可)
    不加分号会自动作为返回值
    而加了分号不会有返回值
    这个等价于return a * fact(a - 1);
    */
}
fn calculate_length(s: &String) -> usize {
    //借用允许引用数据而不获取所有权
    s.len()
}
