// p28. 문자열을 숫자 벡터로 만들기
//
// 한 줄에 들어온 정수들을 Vec<i32>로 저장한 뒤 출력해라.
//
// 예시 입력:
// 10 20 30
//
// 예시 출력:
// [10, 20, 30]
//
// 연습 포인트:
// - split_whitespace()
// - map()
// - collect::<Vec<_>>()
// - println!("{:?}", numbers)

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: Vec<i32>로 collect한 뒤 Debug 포맷으로 출력해라.

    let vn : Vec<i32> = input.trim().split_whitespace().map(|x| x.parse::<i32>().expect("not a integer")).collect(); 
    println!("{:?}",vn); 
}

