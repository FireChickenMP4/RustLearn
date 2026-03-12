use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;
use tokio::sync::Mutex as tokio_mutex;
use tokio::sync::mpsc as tokio_mpsc;
use tokio::task;

#[tokio::main]
pub async fn concurrence() {
    //在ownship里面提到了并发
    //这里更详细的写一下
    //先说线程的并发
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("子线程: {}", i);
            thread::sleep(Duration::from_millis(100));
        }
    });
    for i in 1..=3 {
        println!("主线程: {}", i);
        thread::sleep(Duration::from_millis(100));
    }
    handle.join().unwrap(); //等待子线程结束

    //消息传递
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        tx.send("Hello!").unwrap();
    });

    let received = rx.recv().unwrap();
    println!("收到: {}", received);

    //共享状态(Mutex)
    let counter = Arc::new(Mutex::new(0));

    let mut handles = vec![];
    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        //直接counter.clone也行,只不过一个方法调用一个关联函数罢了
        //但是Arc这样更豪看显式
        let handle = thread::spawn(move || {
            for _ in 0..10 {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
            //这里要把Arc<counter>所有权转进去，因为线程声明周期可能超过借用
            //编译器会拒绝
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("结果: {}", *counter.lock().unwrap());

    //然后来说Future trait和async/await语法
    //这里异步运行库用Tokio
    //异步跟线程比开销比较小
    //适合IO密集型
    //而线程适合CPU密集型
    //然后就是tokio好像是纯协作式
    //必须要通过.await主动让出CPU
    let (tx, mut rx) = tokio_mpsc::channel(32);

    let task1 = task::spawn(async move {
        tx.send("Hello Tokio!").await.unwrap();
    });

    let task2 = task::spawn(async move {
        while let Some(msg) = rx.recv().await {
            println!("收到: {}", msg);
        }
    });

    let _ = tokio::join!(task1, task2);

    //Tokio的共享
    let counter = Arc::new(tokio_mutex::new(0));

    let mut handles = vec![];
    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = tokio::task::spawn(async move {
            for _ in 0..10 {
                let mut num = counter.lock().await;
                *num += 1;
            }
            //这里要把Arc<counter>所有权转进去，因为线程声明周期可能超过借用
            //编译器会拒绝
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    println!("结果: {}", *counter.lock().await);

    //这只是简单介绍，之后要更详细的学tokio
    //并且说tokio有些时候是性能更差的
    //同步和异步之间也有对应的优势区间
}
