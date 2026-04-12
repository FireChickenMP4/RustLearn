pub fn iterator() {
    //Rust 中的迭代器是处理集合数据的核心抽象
    //提供惰性求值、零开销抽象和内存安全的序列操作
    //零开销抽象：编译后常与手写循环性能相当甚至更优（因边界检查消除）
    //惰性链：vec.iter().map(...).filter(...) 仅在被消费时才执行，不产生中间集合
    //Iterator trait核心是
    //fn next(&mut self) -> Option<Self::Item>
    //每次调用返回下一个元素或 None

    //典型来源
    let v = vec![1, 2, 3];
    //let refv = v.iter(); //不可变引迭代 &T
    //let mutv = v.iter_mut(); //可变引用迭代 &mut T
    //let ownedv = v.into_iter(); //所有权转移迭代 T
    //v.into_iter(); use of moved value

    //迭代器方法主要分两种

    //适配器方法（惰性求值）
    //转换迭代器类型，不立即执行，返回新迭代器
    let nums = (0..10)
        .filter(|x| x % 2 == 0) // 过滤偶数
        .map(|x| x * x) //平方
        .take(3) //取前三个
        .skip(1) //跳过第一个
        .enumerate() //添加索引(usize,T)
        .zip(v) //与另一迭代器配对
        //不是笛卡尔积而是按照数量一一配对，所以只用到了1和2
        .flat_map(|((i, val), another)| vec![((i, val), another), ((i, val * 2), another * 3)]);
    //展开嵌套迭代

    //消费者方法（触发执行）
    //消耗迭代器，产生最终值或副作用
    let sum: i32 = (1..=100).sum(); // 求和
    println!("sum: {}", sum);
    let min = [5, 2, 9].iter().min(); // 最小值
    println!("min: {}", min.unwrap());
    let all_positive = [1, -2, 3].iter().all(|&x| x > 0); // 是否全满足条件
    println!("all_positive: {}", all_positive);
    let first_even = (1..).find(|&x| x % 2 == 0); // 查找第一个偶数
    println!("first_even: {}", first_even.unwrap());
    let folded = (1..5).fold(0, |acc, x| acc + x); // 累加器 (1+2+3+4)
    println!("folded: {}", folded);

    //收集为集合
    //使用 collect() 将迭代器转为容器，需指定目标类型
    let nums_vec: Vec<_> = nums.collect();
    println!("numsVec: {:?}", nums_vec);
    //numsVec: [((0, 4), 1), ((0, 8), 3), ((1, 16), 2), ((1, 32), 6)]
    let hash: std::collections::HashSet<_> = "abca".chars().collect();
    println!("hash: {:?}", hash);

    //常见场景示例
    use std::fs::File;
    use std::io::{BufRead, BufReader};

    fn read_lines() -> std::io::Result<Vec<String>> {
        let file = File::open("data.txt")?;
        let reader = BufReader::new(file);
        reader.lines().collect()
    }

    let result = read_lines();
    match result {
        Ok(lines) => {
            println!("{:?}", lines);
        }
        Err(e) => {
            println!("error: {}", e);
        }
    }
    //["qwq", "awa", "=w="]
    //反正逐行读取出来了嘛

    //以及无限迭代器
    let fib = (0..).scan((0, 1), |state, _| {
        let next = state.0 + state.1;
        *state = (state.1, next);
        Some(state.0)
    });
    println!("{:?}", fib);
    //Scan { iter: 0.., state: (0, 1) }
    let first_ten: Vec<_> = fib.take(10).collect();
    println!("fib: {:?}", first_ten);

    //自定义迭代器
    //为自定义类型实现Iterator trait
    struct Counter {
        count: u32,
    }

    impl Iterator for Counter {
        type Item = u32;
        fn next(&mut self) -> Option<Self::Item> {
            self.count += 1;
            if self.count < 6 {
                Some(self.count)
            } else {
                None
            }
        }
    }
    // 使用: Counter{count:0}.collect::<Vec<_>>() -> [1,2,3,4,5]
    let counter = Counter { count: 0 }.collect::<Vec<_>>();
    println!("counter: {:?}", counter);
}
