// p26. 소유권 확인: 함수에 &str 넘기기
//
// fn print_len(s: &str) 함수를 만들고,
// 입력받은 String을 print_len(&input)으로 넘겨 길이를 출력해라.
//
// 예시 입력:
// hello
//
// 예시 출력:
// 5
//
// 연습 포인트:
// - String은 &str로 빌려줄 수 있다.

use std::io;

// TODO: fn print_len(s: &str)를 만들고 s의 길이를 출력해라.

fn print_len(s: &str) {
    println!("{}",s.len()); 
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    print_len(&input.trim()); 
    // TODO: 줄바꿈을 제거한 뒤 print_len에 &str로 넘겨라.
}

