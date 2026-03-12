use std::{fs::File, io::Read};

pub fn err() {
    //来错误处理
    match read_file("test.txt") {
        Ok(contents) => println!("{}", contents),
        Err(e) => println!("Error: {}", e),
    }
    // panic!("出错了")
    // thread 'main' (47468) panicked at src\err.rs:9:5:
    // 出错了
    // note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    // error: process didn't exit successfully: `target\debug\test.exe` (exit code: 101)

    //数组越界会panic
    // let v = vec![1, 2, 3];
    // println!("{}", v[10]);
    // thread 'main' (50460) panicked at src\err.rs:15:21:
    // index out of bounds: the len is 3 but the index is 10
    // note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    // error: process didn't exit suc=cessfully: `target\debug\test.exe` (exit code: 101)

    //panic Hook机制
    use std::panic;
    panic::set_hook(Box::new(|panic_hook_info| {
        println!("自定义 panic 处理: {}", panic_hook_info);
        //hook_info默认好像是  thread 'main' (xxxxx) ...
    }));

    //.unwrap()
    let contents = read_file("test.txt").unwrap();
    //如果Err，就panic
    println!("{}", contents);
    //或者expect自定义panic信息
    // let contents = read_file("aaa.txt").expect("qwq");
    // thread 'main' (50740) panicked at src\err.rs:27:41:
    // qwq: Os { code: 2, kind: NotFound, message: "系统找不到指定的文件。" }
    // note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    // error: process didn't exit successfully: `target\debug\test.exe` (exit code: 101)

    //组合算子map map_err and_then等
    let parse_number = |s: &str| -> Result<i32, &'static str> {
        s.parse::<i32>().map(|n| n * 2).map_err(|_| "parse error")
        //比如这里直接把ParseIntError转化为&'static str了
    };
    //map和map_err是分别对成功和错误转换，然后如果是另外一个的话不处理
    //这两者是纯转换，所以你发现返回的其实是具体的值
    //特点就是map闭包不会失败（不返回Result）
    //map_err一般用于统一错误类型，或者给错误添加更多上下文
    //而对于and_then和or_else的定位来说
    let validate = |n: i32| -> Result<i32, &'static str> {
        if n > 0 {
            Ok(n)
        } else {
            Err("must be positive")
        }
    };
    let result = parse_number("42")
        .and_then(validate)
        .and_then(|n| Ok(n * 2));
    match result {
        Ok(num) => println!("{}", num),
        Err(str) => println!("{}", str),
    }
    let fallback = |_| -> Result<i32, &'static str> { Ok(100) };
    let result = parse_number("abc").or_else(fallback);
    match result {
        Ok(num) => println!("{}", num),
        Err(str) => println!("{}", str),
    }
    //所以and_then是对成功值应用可能失败的操作（闭包返回新Result而不是单值）
    //错误不处理
    //or_else类似，但是一般都是对错误值应用回复操作
    //当然也能操作成新的Err
    //所以and_then和or_else是可以从Ok -> Err 或者Err -> Ok的,然后类型都还是Result
    //相当于合类型了

    //然后unwrap拓展
    //unwrap_or(默认值)
    println!("{}", "abc".parse::<i32>().unwrap_or(0));
    //unwrap_or_else  通过闭包惰性生成默认值
    println!(
        "{}",
        "abc".parse::<i32>().unwrap_or_else(|_| {
            eprintln!("解析失败，使用默认值0");
            0
        })
    );

    //以及ok_or ok_or_else
    //这俩是将Option转换为Result
    let value: Option<&str> = Some("42");
    let result = value.ok_or("值不存在");
    match result {
        Ok(str) => println!("{}", str),
        Err(str) => println!("{}", str),
    }
    //ok_or_else和unwrap_or_else用法类似

    //然后是as_ref和as_mut在错误处理中的作用
    //是转换成引用以及转换为可变
    //也就是Option<T> => Option<&T>
    //而不是Option<T> => &Option<T>

    let mut x = Some(String::from("42"));
    if let Some(v) = x.as_ref() {
        println!("v = {}", v);
    }
    if let Some(v) = x.as_mut() {
        *v = String::from("abc");
        println!("v = {}", v);
    }
    match x {
        Some(str) => println!("{}", str),
        None => println!("值不存在"),
    }
    //x这样就消费掉了，然后并没有在前面消费掉，说明前面的都是引用
    //还有一种写法是
    // if let Some(ref v) = x {
    //     // 使用 ref 模式
    //     println!("{}", v); // v: &String
    // }
    //这样可以获得内部值引用

    //然后我这里发现一个事情
    //x.as_ref() => &x 也是可以的
    //但是这并非表面上显示的
    //而是存在隐式的类型匹配
    //2021和2024表现略微不同
    //https://doc.rust-lang.org/edition-guide/rust-2024/match-ergonomics.html
    //这是匹配借用限制
    //大概就是在模式中，只有当导致该绑定的模式完全显式（即未使用匹配借用）时
    //才允许在绑定上使用 mut、ref 或 ref mut。
    //let &[&mut [ref x]] = &[&mut [()]]; // x: &()
    //这种模式被称为完全显式，因为它没有省略（即"跳过"或"传递"）匹配对象中的任何引用。
    //let [[x]] = &[&mut [()]]; // x: &()
    //而这不是完全显式
    //在匹配借用规则下，当我们逐步将模式与匹配对象进行匹配时，会跟踪一个默认绑定模式。
    //该模式可以是 move、ref mut 或 ref 之一，初始为 move。
    //当遇到绑定时，除非提供了显式绑定模式，否则将使用默认绑定模式来确定绑定的类型。
    //而let [x] = &[()]; // &()
    //这个是因为&修改了默认绑定，变成了ref
    //以及有更复杂杂七杂八的东西
    //具体建议再看一遍文档
    //不深究了

    //简单来说就是首先因为类型匹配解引用了一次Option
    //然后&导致默认绑定是ref
    //于是Some借用了Option里面的值
    //可以简单理解为语法糖？但是有理解上的风险
    //或者说你理解为rust为了保障安全于是将里面的自动设置为引用了
    //至于机制对其他容器类生不生效，等我们到智能指针再说
}

fn read_file(path: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    //?传播错误
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}
