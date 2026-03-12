pub fn operator() {
    /*
    算数运算符
    +-*%/都是有的
    但是rust没有** ^的乘方运算符
    ^是按位异或
    乘方可以用内置的pow或powf方法
    */
    let base: i32 = 2;
    println!("2^3 = {}", base.pow(3));
    let f: f64 = 4.0;
    println!("4^0.5 = {}", f.powf(0.5));

    //关系，逻辑运算符 都有的，与c一致
    //位运算符差不多，除了按位取反是!而不是~

    /*
    然后就是赋值和复合赋值运算符，都有的
    就是+= -=之类的
    但是没有++ --
    甚至Rust会提醒你，换成+=1
    */

    //其他常见运算符
    //..范围不含右端
    for i in 1..5 {
        println!("{}", i);
    }
    //..=包含右端
    for i in 1..=5 {
        println!("{}", i);
    }
    //类型转换 as
    println!("{}", 10.1 as i32);
    println!("{}", -2.1 as i32);
    //向零取整

    // * & 解引用和取引用
    let ptr: &i32 = &base;
    /*
    *ptr = 1;
    就算 base 是mut
    也非法
    因为指针是不可变引用
    &i32是个引用，所以
    除非下面这种
    一会再说
    */
    println!("address: {},value: {}", ptr, *ptr);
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
    println!("address: {:p},value: {}", ptr, *ptr);

    let mut x = 5;
    println!("{}", x);
    let raw_ptr = &mut x as *mut i32;
    unsafe { *raw_ptr = 1 };
    println!("{}", x);
    /*
    原始指针*mut i32类似C的指针
    但必须在unsafe块中使用
    因为编译器无法验证其安全性。
    通过安全引用修改
    */
    let ptr1 = &mut x;
    //这样是可变引用
    *ptr1 = 2;
    println!("{}", x);
}
