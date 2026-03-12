pub fn string() {
    //我们来更详细的说一下字符串
    //rust的字符串主要是
    //只读的借条和可修改的笔记本

    //&str
    //现在看这个很明显了，这是不可变引用嘛
    //所以是只读的借条
    let message = "你好";
    //这样这个message就是&str
    //然后这个"你好"是&'static str
    //当然当你试图加mut的时候
    let mut anothermessage = "世界";
    println!("{0},{1}", message, anothermessage);
    anothermessage = "123";
    //这就是个常规意义上感知的字符串变量
    //当然不能把原本字符串改了,因为是字符串常量嘛
    //虽然我也想不到有什么骚操作能访问到就是了

    //String
    //这个就是字符切片了
    let mut note = String::from("牛奶");
    //from是个构造函数
    //当然其有mut属性才能修改，如果没有自然也不能修改
    note.push_str("和面包");
    println!("{0},{1}", note, anothermessage);

    //然后说两个方法
    //to_string
    //&str -> String
    let borrow = "牛奶";
    let owned = borrow.to_string();
    println!("{}", owned);
    //然后不要让String调用这个方法，这样会再复制一份
    //除非真要一份独立副本
    //as_str
    let s = String::from("abc");
    let view = s.as_str();
    println!("{}", view);

    //然后就是String -> String有所有权转移
    //但是&str -> &str没有（想来也是，不能说只有一个人能说hello）
    //但是说其实是&str实现了Copy trait(可以简单按位复制)
    //相当于给借书卡，原先卡也不会失效
}
