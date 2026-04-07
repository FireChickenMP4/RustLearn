use std::sync::Arc;
use std::{rc::Rc, thread};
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
    //（比如多个线程同时访问、或是在运行时才能确定的借用关系）但程序员知道这样做是安全的
    //这时就需要运行时检查借用规则。动态借用的类型会在运行时记录当前的借用状态
    //如果违反了规则，就会触发 panic（单线程）或阻塞/错误（多线程）
    //这些类型都提供了内部可变性：你可以在拥有不可变引用
    // （如 &Mutex<T>）的情况下修改内部的值，因为它们将借用检查推迟到了运行时
}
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
