pub fn variant() {
    //我们来稍微详细一点唠叨变量
    //首先就是说rust的惊为天人的普通变量
    //它叫不可变变量
    //可变要加上mut前缀
    let var1 = 1;
    let mut var2 = 2;
    // var1 = 1;
    // cannot assign twice to immutable variable `var1`
    //它甚至2没用上都会报警，他真的，我哭
    println!("{}", var2);
    var2 = 3;
    //那不可变变量跟常量有什么区别呢？
    //常量必须是个编译前（或者说编译时）就确定的数，也就是确定的内容
    //但是变量可以接收，比如说返回值，其实也就是可以是表达式赋值了
    const MAX: u32 = 10000;
    //然后就是常量rust会提醒你，最好都是upper name
    //也就是全大写，有点宏定义的的感觉了
    //以及说不像变量可以让编译器自行推断
    //（虽然代码提示也会显示是什么类型就是了）
    //但是常量必须要写明类型
    //当然也不能上mut标签
    //unuse也是会爆warn的

    //感觉这个不可变和可变变量的概念跟其所有权概念紧密相连
    //用盒子来想会好一些

    println!("{0},{1},{2}", var1, var2, MAX);

    /*
    然后Rust能重影，是"重新绑定"
    也就是变量名称可以被重新使用的机制
    此后在该作用域内再使用该名称访问的是新变量
    重影与可变变量的赋值不是一个概念
    重影是指用同一个名字重新代表另一个变量实体
    其类型、可变属性和值都可以变化
    但可变变量赋值仅能发生值的变化。
    */
    {
        let var2 = 1;
        println!("{}", var2);
    } //就算都在variant函数里也可以重影，这里只是最常见的结构体内外重影，我觉得
    println!("{}", var2);
    //然后说其除了类型以及可变性可以变化以外的特性是
    //旧的变量其实还在，只是无法用这个名称来访问了
    //比如：
    let s = String::from("hello");
    {
        //此时是创建了一个新变量
        //然后把所有权移交到新变量身上了
        let s = s;
        println!("{}", s);
    }
    //此时因为离开作用域，自动被drop释放掉内存了
    //但对于实现了Copy trait的类型，比如整形和布尔值等，赋值操作会复制值而非移动（和正常赋值的行为相同）

    //接下来说说指针
    let ptr1 = &var1;
    println!("{}", *ptr1);
    //当然指针本身是一个不可变变量，没法改变指向的变量
    //以及不能通过ptr改变var的值
    //想要改变需要可变引用
    //并且本身var需要可变才能修改嘛
    let ptr2 = &mut var2;
    //但是注意指针是不可变的，也就是不能改指向
    *ptr2 = 5;
    println!("{}", var2);

    //然后说，在同一时间，对于同一个数据，只能存在一个可变引用或者多个不可变引用
    //以及也不能同时有可变和不可变引用
    //这下看懂了，RLock嘛，防止数据竞争
    // let ptr3 = &var2;
    // println!("{0},{1}", ptr2, ptr3);
    // cannot borrow `var2` as immutable because it is also borrowed as mutable
    // immutable borrow occurs hererustcClick

    //然后说，有没有常指针呢？
    //rust里面是并不直接有的
    //但是不可变指针用不可变引用，就类似C++里面的 const *T了
    println!("address: {},value: {}", ptr1, *ptr1);
    /*
    这样输出是 2 2
    Rust强调安全性而非直接内存操作
    Rust指针不只是一个简单的内存地址
    它还包含"溯源"(Provenance)信息
    不仅记录了地址,还记录了你有权进入哪些房间(
    {:p}格式化显示可以显示地址
    这里实际上应该是沾了main函数debug的光
    正常情况下直接用{}引指针会编译错误，因为没实现display
    这里应该是自动转成{:?}了，这个debug行为对于原始指针*const T和*mut T会输出地址
    对于引用指针&T（以及智慧指针，虽然还不知道是个什么）会显示内布值的Debug显示
    （虽然好像直接输出的值，我也不知道debug在哪里了）
    */
    //回来才知道，大概是rust自动解引用了。。。
    //原始指针不会有对应现象
    //因为原始指针不会自动解引用
    //并且会报错
    // `*const i32` doesn't implement `std::fmt::Display`
    // the trait `std::fmt::Display` is not implemented for `*const i32`
    // in format strings you may be able to use `{:?}` (or {:#?} for pretty-print) instead
    // the trait `std::fmt::Display` is implemented for `i32`
    //因为{}是Display的占位符，而原始指针没有实现Display trait

    println!("address: {:p},value: {}", ptr1, *ptr1);

    let mut x = 5;
    println!("{}", x);
    let raw_ptr1 = &mut x as *mut i32;
    let raw_ptr2 = &x as *const i32;
    unsafe {
        println!("{}", *raw_ptr2);
        *raw_ptr1 = 1;
    };
    println!("{}", x);
    /*
    原始指针*mut i32（还有个指向常量的const *T）类似C的指针
    但必须在unsafe块中使用因为编译器无法验证其安全性
    和引用不同，其不受rust借用规则限制
    通过安全引用修改
    */

    //然后说点结构体，26.3.10
    #[derive(Debug, Clone)]
    struct User {
        name: String,
        email: String,
        age: u32,
    }
    let user = User {
        name: String::from("FireChickenMP4"),
        email: String::from("123@example.com"),
        age: 32,
    };
    let mut user2 = User { ..user };
    //结构体更新语法 ..user
    //会新建 User 实例，然后对于没显式列出的所有字段
    //从user中获取，当然是复制或移动，看 Copy trait 了
    println!("{}", user.age);
    user2.email = String::from("new@example.com");
    user2.name = String::from("FireChickenMP3");
    println!("{:?}", user2);

    //但是age没事
    //这样user2可以修改对应字段
    //如果想保留user的所有权
    //则要为User派生Clone
    //或者显式列出一些字段
    //这里加了派生宏 #[derive(...)]
    //当然也能手写实现
    // impl Clone for User {
    //     fn clone(&self) -> Self {
    //         User {
    //             name: self.name.clone(),
    //             email: self.email.clone(),
    //             age: self.age,
    //         }
    //     }
    // }
    let user3 = User { ..user2.clone() };
    println!("{:?}", user3);

    //以及结构体方法
    //impl 结构体名字 是为其实现固有方法，这种不依赖于trait
    //impl trait for 结构体名字 这种是用的trait，trait也不能和结构体重名
    #[derive(Debug)]
    struct Rectangle {
        width: u32,
        height: u32,
    }

    impl Rectangle {
        fn area(&self) -> u32 {
            self.width * self.height
        }

        fn set_width(&mut self, width: u32) {
            self.width = width;
        }
        fn set_height(&mut self, height: u32) {
            self.height = height;
        }

        // 静态方法（关联函数）
        fn square(size: u32) -> Rectangle {
            Rectangle {
                width: size,
                height: size,
            }
        }
        //如果不写self就不能调用字段
        //这种是关联函数
        //不能通过实例调用，只能通过Rectangle::square(10)调用
    }
    let mut rec1 = Rectangle::square(1);
    rec1.set_height(2);
    rec1.set_width(3);
    println!("{:?}", rec1.area());

    //来说trait
    trait Summary {
        fn summarize(&self) -> String;

        //默认实现
        fn summarize_author(&self) -> String {
            String::from("(Unknown)")
        }
    }

    struct Article {
        title: String,
        author: String,
    }
    impl Summary for Article {
        fn summarize(&self) -> String {
            format!("{} by {}", self.title, self.author)
        }

        //当然可以覆写方法
        fn summarize_author(&self) -> String {
            self.author.clone()
        }
    }
    let article = Article {
        title: String::from("test"),
        author: String::from("awa"),
    };
    println!("{}", article.summarize());
    println!("{}", article.summarize_author());

    //来说泛型
    fn largest<T: PartialOrd>(list: &[T]) -> &T {
        let mut largest = &list[0];
        for item in list {
            if item > largest {
                largest = item;
            }
        }
        largest
    }
    //Ord和PartialOrd的区别在于全序与否
    //ps: Ord是PartialOrd的子集，更严格
    //PartialOrd是部分有序的类型，其定义了 partical_cmp,返回Option<Ordering>
    //因为有些值可能无法比较
    //比如浮点数的NaN
    //所以有这个
    //并且
    //This trait should only contain the comparison logic for a type
    //if one plans on only implementing PartialOrd but not Ord.
    println!("{}", largest(&Vec::<i32>::from([1, 2, 3, 4, 0, 6, -1])));
    //这种写法是turbofish ::<T>
    //手动指定类型
    //turbofish 必须放在路径（如 Vec、parse）后面，且前面要有 ::
    //调用一个泛型函数，但返回值没有被绑定到特定类型的变量。
    //使用 collect 方法将迭代器转换为集合时，无法确定要收集成什么类型。
    //创建空容器时，无法推断元素类型。
    println!(
        "{}",
        largest(&[1.0, 2.0, 3.1, 4.5, 0.0, 6.4, f64::NAN, -1.8])
    );
}
