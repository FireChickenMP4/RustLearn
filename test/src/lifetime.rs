pub fn lifetime() {
    //来看看rust的核心机制之一，lifetime
    //生命周期是 Rust 中用来保证引用始终有效的一套机制
    //每个引用都有其生命周期
    //即该引用所指向的数据保持有效的代码区域
    //Rust 编译器通过借用检查器（borrow checker）来比较引用的生命周期
    //确保不会出现悬垂引用（dangling reference）
    //即引用了一个已经被释放的内存。
    //生命周期注解并不改变引用的实际存活时间
    //它们只是描述了多个引用之间的生命周期关系，帮助编译器进行验证。
    let s1 = "你好";
    let s2 = "qwqawa";
    println!("{}", longest(s1, s2));
    let result;
    //后面要有可推导出来类型才不会报错让你指定类型
    let x = 60;
    {
        let y = 100;
        result = max(&x, &y);
        println!("{}", result);
        let a = first(&x);
        println!("{}", a);
    }
    // println!("{}", result);
    //这一行会导致 result = max(&x,&y); 报错
    //`y` does not live long enough
    //borrowed value does not live long enough
    println!("{}", second(&x));
    println!("Version:{}", version());
    multi_thread();
}
// fn max<T: Ord>(x: &T, y: &T) -> &T {
//     x.max(y)
// }
//Ord alias <, >, <=, >=
//missing lifetime specifier
//this function's return type contains a borrowed value,
//but the signature does not say whether it is borrowed from `x` or `y`
//写法是错误的，这个大概意思就是说，你返回了一个借用值，就是不可变引用值&T
//但是你没有说明这个是引用x指向的数据还是引用y指向的数据
//也就无法确定引用的有效范围（生命周期）
//这样借用检查器（borrow checker）会哈气

//一般的解决方法是给参数和返回值标注相同的生命周期
//这样会告诉编译器，返回值的生命周期与两个参数的生命周期中较小者相同
//（取交集）
//详细可以看lifetime内部调用注释

fn max<'a, T: Ord>(x: &'a T, y: &'a T) -> &'a T {
    x.max(y)
}
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() < y.len() { y } else { x }
    //这里len返回的是字节数而不是字符数
    //你好和qwqawa都是六字节，所以默认相等返回第一个了
}

//'static
//或许查看字符串类型就发现了
//其是&'static str类型
//这个'static就是生命周期随着整个程序
//当然static类型生命周期也是'static
//而可变静态变量需要unsafe访问

//而'static作为trait bound
//也就是 <T: 'static>
//表示不包含任何非'static的引用
//i32 满足 'static 因为有自己的数据，没有引用
//&'a i32 当'a是'static才行（说来'a这个生命周期泛型可以接收，且接收的最大生命周期就是'static）
//String 满足，有数据
//&'static str 满足
//这个常见用途是：当我们需要将类型存储到某个容器中
//并且希望该容器不依赖于任何局部生命周期时
//会使用 T: 'static
//例如在异步编程中，std::thread::spawn 要求闭包捕获的所有数据都是'static
//因为线程可能比当前作用域存活更久

//然后有些可能的误解
//'static变量不是永远不变的（静态变量也不是）
//'static的引用都在全局作用域：
//虽然静态变量确实是全局的，但 'static 引用也可以指向在堆上分配的数据
//只要该数据永远不会被释放（例如使用 Box::leak 泄露内存，获取 &'static mut T）
//let x: &'static mut [u32;3] = Box::leak(Box::new([1,2,3]));
//'static并不意味着变量：
//比如main里面声明了
// let s: &'static str = "hello";
// s作用域仍然受限于代码块，但是数据本身存在
//'static 意味着变量永远不会被释放：
//T: 'static 并不意味着 T 类型的值永远存在，而是说 T 不包含非 'static 的引用
//因此 T 可以安全地存储在任意地方（包括静态变量、线程等）
//例如，一个 String 值可以在函数中创建并在返回后释放，但它满足 T: 'static

//最后是实现自定义类型时的'static
//当实现一个需要存储引用的类型时，通常需要指定生命周期参数
//如果希望类型能够持有任意生命周期的引用，就需要使用泛型生命周期
//如果希望类型只持有 'static 引用，则可以直接使用 &'static T

fn multi_thread() {
    let s = String::from("hello");
    std::thread::spawn(move || {
        println!("{}", s);
    })
    .join()
    .unwrap();
}

fn version() -> &'static str {
    "1.0.0"
}

//或许会疑惑了,那我有些有引用的情况，没写生命周期标识
//那也通过编译了啊？
//其实是rust编译器的自动推导
//如果说你返回值没有引用类型
//rust也就根本不用让你告诉它所谓返回值生命周期了
//而默认的是每个引用有自己单独的生命周期

//比如
// fn foo(x: &str, y: &str) { ... }
//其会自动推导为
// fn foo<'a,'b>(x: &'a str,y: &'b str) { ... }
//这里输入是两个不同的引用，它们可能来自不同的来源
//生命周期不一定相同，所以被分别标记为 'a 和 'b

//还有就是如果你输入就一个引用，输出还是个引用
//那直接推导出来相同生命周期就可以了呀
// fn first_word(s: &str) -> &str { ... }
//其会自动推导为
// fn first_word<'a>(s: &'a str) -> &'a str { ... }

//对于方法，你&self 和&mut self，那自然默认用的是self的生命周期
// impl Struct {
//     fn get_field(&self) -> &str { ... }
// }
//其会自动推导为
// impl Struct {
//     fn get_field<'a>(&'a self) -> &'a str { ... }
// }

//如果说像是max longest这样的形式
//多对一或多对多 （一对多正常情况下也是生命周期明确的）
//就无法自动推导
//编译器并不是真的去分析函数体内部的代码来决定生命周期标注
//而是根据上述固定规则为函数签名补全生命周期参数
//这些规则是静态的、语法层面的，不依赖函数实现
//补全后的签名用于后续的借用检查
//如果函数体内的代码不符合这些生命周期约定
//（例如返回了一个局部引用），借用检查器会再给出错误。

//比如
// fn first(x: &i32) -> &&i32 {
//     let y = x;
//     &y //就算是&x 也不行
//     //更常见的是直接返回一个新的量。。。
// }
//cannot return reference to local variable `y`
//returns a reference to data owned by the current function
//即不能返回局部引用，因为生命周期结束了

// 另外一提，刚才突然
fn first(x: &i32) -> &i32 {
    let y = x;
    &&&&&&y
    //这样是没问题的，返回竟然会解引用
    //也就是解引用的时候rust是会自动剥皮到合适的地步
    //方法调用也是如此
    //但是对原始指针不会自动解引用
    //剥皮剥完是x，x生命周期没问题，就返回了
    //？！强强？！
}
fn second(x: &i32) -> &i32 {
    let y = x;
    y
    //这也是没问题的
    //这个应该是复制了x，所以生命周期跟着x走
}
