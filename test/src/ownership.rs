pub fn ownership() {
    //来看看rust的核心机制之一，ownership

    //一般对于实现了Copy trait的类型
    // = 赋值是复制值
    //而对于一些比较复杂的类型
    // = 是所有权转移
    let s1 = String::from("你好");
    println!("{}", s1);
    let s2 = s1;
    // println!("{}", s1);
    // borrow of moved value: `s1`
    // value borrowed here after move
    println!("{}", s2);
    //这里是所有权转移了(Move)
    let s1 = String::from("你好");
    let s2 = s1.clone();
    //这是复制(Clone)
    println!("{0},{1}", s1, s2);
    let s1 = String::from("你好");
    let s2 = &s1;
    //这是借用(Borrow)
    //当然不可编辑，因为本身就是不可变引用
    println!("{0},{1}", s1, s2);

    //然后是引用计数智能指针Rc<T>
    use std::env::args;
    use std::rc::Rc;
    let echo = |content: Rc<String>| {
        println!("{content}");
    };
    let content = Rc::new(args().last().unwrap());
    //unwrap会再有值返回值，有错误的时候panic
    //unwrap_or(DEFAULT)则是有一个默认值兜底
    //unwrap_or_else(闭包)
    //Rc<T>（Reference Counted）允许在单线程中拥有多个所有者
    //每次调用clone（）不会克隆底层数据，只是增加内部的引用计数
    //当最后一个Rc离开作用域的时候，数据才会被释放
    //这个示例中，content 被包装成 Rc<String>
    //然后传递给 echo 多次，所有权的共享通过引用计数实现
    // echo(content);
    //当然这样依然是move掉了的
    //会让后面报错
    //但是相当于是说不是正确用法
    echo(content.clone());
    echo(content.clone());

    //单线程中的可变性
    #[derive(Default)]
    struct Counter {
        count: u64,
    }
    impl Counter {
        fn increase(&mut self) {
            self.count += 1;
        }
    }
    //结构体后是不必要的分号，rust会报warn
    let mut counter = Counter::default();
    for _ in 0..100 {
        counter.increase();
    }
    println!("{}", counter.count);
    //在单线程中，我们可以通过 &mut self 可变借用来修改数据
    //这里 counter 被声明为 mut，然后循环中反复调用 increase
    //每次都是可变借用，且在同一线程内，符合借用规则。

    //多线程尝试直接共享
    // use std::thread;
    // let mut counter = Counter::default();
    // let mut handles = vec![];
    // for _ in 0..100 {
    //     let handle = thread::spawn(|| {
    //         counter.increase();
    //     });
    //     handles.push(handle);
    // }
    //cannot borrow `counter` as mutable more than once at a time
    //`counter` was mutably borrowed here in the previous iteration of the loop
    //多线程中，直接尝试将 counter 移动到线程闭包内会导致所有权转移
    //但每个线程都需要拥有 counter，这违反了唯一所有权的规则
    //编译器会报错，指出 counter 被移动到了第一个线程中，无法再被其他线程使用

    //那么使用Arc<T>实现线程间共享
    // use std::sync::Arc;
    // use std::thread;
    // let counter = Arc::new(Counter::default());
    // let mut handles = vec![];
    // for _ in 0..100 {
    //     let counter = counter.clone();
    //     // 克隆 Arc，增加引用计数
    //     let handle = thread::spawn(move || {
    //         counter.increase();
    //     });
    //     handles.push(handle);
    // }
    //cannot borrow data in an `Arc` as mutable
    //trait `DerefMut` is required to modify through a dereference,
    //but it is not implemented for `Arc<Counter>`
    //Arc<T>是Rc<T>的线程安全版本，可以再多线程间共享所有权
    //但是Arc<T>默认只提供数据的不可变访问（&T）,increase需要&mut self

    //于是使用Arc<RwLock<T>>实现线程安全的可变共享
    use std::sync::{Arc, RwLock};
    use std::thread;
    let counter = Arc::new(RwLock::new(Counter::default()));
    let mut handles = vec![];
    for _ in 0..100 {
        let counter = counter.clone();
        // 克隆 Arc，增加引用计数
        let handle = thread::spawn(move || {
            counter.write().unwrap().increase();
            //获取写锁，可变借用
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    println!("{}", counter.read().unwrap().count);
    //当然其实还有更详细的
    //这里先不展开了
    //请见ownership.md
    //对于动态借用和本地（单线程）和线程间共享的区别
    //其实就是Rc<T>和Arc<T>引用计数智能指针和正常所有权管理的区别
    //然后其他的就是单线程Cell RefCell
    //多线程AtomicT Mutex<T> RwLock<T>与Rc<T>和Arc<T>的互相组合罢了
}
