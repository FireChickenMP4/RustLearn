use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    sync::{Arc, Mutex},
    thread,
};
pub fn smartpointers() {
    //其实智能指针在Ownership那里就有介绍了
    //Ownership.md更是很全面
    //但是说这里还是列出一下

    //首先是Rc<T>和Arc<T>
    //这两个是多重所有权
    //一个单线程一个多线程
    //通过引用技术跟踪共享值所有者的数量
    //如果只是这两者单独使用不可变
    let a = Rc::new(5);
    let b = Rc::clone(&a);
    println!("{},{}", a, b);
    let mut handles = vec![];
    let num = Arc::new(114514);
    for _ in 0..5 {
        let temp = Arc::clone(&num);
        let handle = thread::spawn(move || {
            println!("{}", temp);
            //这里闭包（线程）可能比当前函数活的久
            //而num属于当前函数
            //如果说当前函数把num释放掉
            //闭包可能就会使用导致悬垂指针
            //所以要把所有权move进来
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }

    //然后说一下Box，其实正常来说应该先说Box
    //Box是最简单的智能指针
    //用于在堆上分配内存，并将所有权转移给Box
    //用途
    //当类型大小在编译时未知，但需要确切大小的上下文（如递归类型）时使用
    //当希望转移大量数据的所有权而不复制时（Box 只移动指针）
    //当希望拥有一个实现了特定 trait 的对象（trait 对象）时
    let s1 = String::from("awa");
    let s2 = Box::new(s1);
    // println!("{}", s1); 所有权转移了
    println!("{}", s2);
    //递归类型
    // enum List {
    //     Cons(i32, Box<List>),
    //     Nil,
    // }
    //熟悉吗，链表 ListA =▲(等号德尔塔，好像是德尔塔规约，递归条件下成立) μX.Unit+(A*X)
    //nilA : ListA =▲ fold(inLeft unit)
    //consA: A->ListA->ListA =▲ λhd:A.λtl:ListA.fold(inRight<hd,tl>)
    enum List {
        Cons(i32, Box<List>), //如果直接List
        //recursive type `List` has infinite size
        Nil,
    }
    fn print_list(list: &List) {
        match list {
            List::Cons(val, next) => {
                println!("{}", val);
                print_list(next);
            }
            List::Nil => (),
        }
    }
    struct BigData {
        data: Box<[u8]>, // 1MB 的数据
    }
    fn process_data(data: Box<BigData>) {
        println!("Processed data (first byte: {})", data.data[0]);
    }
    let lista = List::Cons(
        1,
        Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
    );
    print_list(&lista);
    //当数据体积较大时，如果按值传递（所有权转移），默认会进行逐字节的复制（深拷贝）
    //使用 Box<T> 后，实际数据放在堆上，Box 本身只是一个指针（通常为机器字长）
    //移动 Box 时只复制指针，不会复制堆上的数据，因此非常高效
    // #[derive(Debug)]
    // struct BigData {
    //     data: [u8; 1_000_000], // 1MB 的数据
    // }
    let data = vec![0u8; 1_000_000].into_boxed_slice();
    let big_box = Box::new(BigData { data: data });
    process_data(big_box);
    //emm直接写定长数组也会栈溢出，因为本身再转化为Box的途中就会爆掉
    //Vec也是存在堆上的
    //使用 Box<[u8]> 作为结构体字段，既保持了所有权的转移效率，又避免了栈溢出

    //然后是RefCell和Cell
    //两者都是动态借用 (单线程)
    //静态借用是编译器在编译时帮你检查规则，动态借用是程序在运行时自己检查规则
    //某些情况下，编译器在编译时无法确定借用是否合法
    //（比如多线程同时访问或者在运行时才能确定的借用关系）但程序员知道这样做是安全的
    //这时就需要运行时检查借用规则。动态借用的类型会在运行时记录当前的借用状态
    //ps: 但是RefCell和Cell是单线程
    //如果违反了规则，就会触发 panic（单线程）或阻塞/错误（多线程）
    //这些类型都提供了内部可变性：你可以在拥有不可变引用
    // （如 &Mutex<T>）的情况下修改内部的值，因为它们将借用检查推迟到了运行时
    let x = RefCell::new(5);
    {
        let mut y1 = x.borrow_mut();
        // let y2 = x.borrow(); 会panic
        //thread 'main' (47624) panicked at src\smartpointers.rs:83:20:
        //RefCell already mutably borrowed
        //note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
        //error: process didn't exit successfully: `target\debug\test.exe` (exit code: 101)
        *y1 += 1;
    }
    println!("x: {}", x.borrow());
    {
        let x = Cell::new(5);
        x.set(7);
        println!("x: {}", x.get());
        let str = Cell::new(String::from("qwq"));
        str.set(String::from("awa"));
        //有所有权的没法用get，不如说如果内部是实现了copy的可以高效修改
        println!("str: {}", str.take());
        println!("str: {}", str.take());
        str.set(String::from("qwert"));
        println!("str: {}", str.replace(String::from("asdfg")));
        println!("str: {}", str.take());
    }

    //Mutex和RwLock老熟人了
    //依旧写个计数器好了
    let mut handles = vec![];
    let counter = Arc::new(Mutex::new(0));
    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let guard = counter.lock();
            match guard {
                Err(e) => println!("error: {}", e),
                Ok(mut num) => {
                    for _ in 0..100 {
                        *num += 1;
                    }
                }
            }
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("counter: {}", counter.lock().unwrap());
    //RwLock同理，就是可以并发读了

    //Weak，是弱引用，为了避免循环引用出现的，理论上正常使用就可以避免循环引用从而能正常递归解构
    //通过upgrade访问数据，downgrade来进行产生弱引用
    //最好的例子是双向链表
    struct Node<T> {
        data: Option<T>,
        prev: RefCell<Weak<Node<T>>>,
        next: RefCell<Option<Rc<Node<T>>>>,
        //这里prev不需要option是本身就有None可以表示空
        //可以Weak::new()一个空的出来
        //而Rc并不可以
        //然后核心的是，RefCell在这里的作用就是为了能修改内部不可变引用指向的节点
        //data用Option是为了避开E0509
    }
    impl<T> Node<T> {
        fn new(data: T) -> Rc<Self> {
            Rc::new(Node {
                data: Some(data),
                prev: RefCell::new(Weak::new()),
                next: RefCell::new(None),
            })
        }
    }
    struct DoubleLinkedList<T> {
        head: Option<Rc<Node<T>>>,
        tail: Option<Rc<Node<T>>>,
    }
    impl<T> DoubleLinkedList<T> {
        fn new() -> Self {
            DoubleLinkedList {
                head: None,
                tail: None,
            }
        }

        fn push_back(&mut self, data: T) {
            let new_node = Node::new(data);
            match self.tail.take() {
                Some(old_tail) => {
                    *old_tail.next.borrow_mut() = Some(Rc::clone(&new_node));
                    *new_node.prev.borrow_mut() = Rc::downgrade(&old_tail);
                    self.tail = Some(new_node);
                }
                None => {
                    //空链表
                    self.head = Some(Rc::clone(&new_node));
                    self.tail = Some(new_node);
                }
            }
        }

        fn pop_front(&mut self) -> Option<T> {
            self.head.take().map(|old_head| {
                match old_head.next.borrow_mut().take() {
                    Some(new_head) => {
                        *new_head.prev.borrow_mut() = Weak::new();
                        self.head = Some(new_head);
                    }
                    None => {
                        //只有一个节点，尾部也要清空
                        self.tail = None;
                    }
                }
                Rc::try_unwrap(old_head).ok().unwrap().data.take().unwrap()
            })
        }
    }
    // 为了演示自动释放，实现 Drop 打印信息
    impl<T> Drop for Node<T> {
        fn drop(&mut self) {
            println!("Dropping node with data: ?"); // 实际无法打印 T，这里仅为演示
        }
    }
    fn print<P: std::fmt::Debug>(list: &DoubleLinkedList<P>) {
        let mut curr = list.head.as_ref().map(Rc::clone);
        while let Some(node) = curr {
            if let Some(ref data) = node.data {
                print!("{:?} ", data);
            } else {
                print!("(empty) ")
            }
            curr = node.next.borrow().as_ref().map(Rc::clone);
        }
        println!()
    }
    {
        let mut dllist = DoubleLinkedList::new();
        dllist.push_back(1);
        dllist.push_back(3);
        dllist.push_back(114);
        print(&dllist);
        dllist.pop_front();
        print(&dllist);
    }
    //Drop看一下是否能正常Drop
    //1 3 114
    //Dropping node with data: ?
    //3 114
    //Dropping node with data: ?
    //Dropping node with data: ?
    //可以发现删除也是可以自动drop的

    //然后还有就是Cow<a',B> 写时克隆了
    //提供只读访问，在需要修改时才克隆数据
    //其是一个枚举
    // pub enum Cow<'a, B: ?Sized + 'a> {
    //     Borrowed(&'a B),              // 借用数据
    //     Owned(<B as ToOwned>::Owned), // 拥有数据（通常是 B 的 owned 版本，如 String 对应 B = str）
    // }
    //无论内部是 Borrowed 还是 Owned
    //对外都实现 Deref<Target=B>，因此可以像使用 &B 一样使用 Cow
    //可以减少不必要的堆复制，尤其适用于字符串处理。
    fn trim(s: &str) -> Cow<'_, str> {
        let trimmed = s.trim();
        if trimmed.len() == s.len() {
            Cow::Borrowed(s)
            //没变化直接借用
        } else {
            Cow::Owned(trimmed.to_string())
            //有变化分配新字符串
        }
    }
    let s = " Hello! ";
    let t = trim(s);
    println!("{}", t); // 输出 "hello"，t 是 Cow，可当 &str 使用
    println!("{}", t);
    let t1 = t.into_owned();
    //t1是String了,消耗掉t
    println!("{}", t1);
    //方法就是
    //&str -> Cow<'_,str> Cow::Borrowed(s) / s.into()
    //String -> Cow<'_,str> Cow::Owned(s) / s.into()
    //Cow<'_,str> -> String .into_owned() / to_string()
    //简单点说就是
    let s = "hello".to_string();
    let mut cow = Cow::Borrowed(&s); // 借用s
    println!("{}", cow);
    println!("{}", &cow);
    //状态一致，而且cow是借用
    //需要变成实际内部的类型
    //into_owned就可以
    cow.to_mut().push('!'); // 此时克隆s，变成 Owned，也就编程一个新的字符串了
    println!("{}", cow);
    println!("{}", cow);
    println!("{}", s);
    // cow 现在拥有自己的 String，原 s 不受影响
}
