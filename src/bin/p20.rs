// p20. 쉼표 split 후 공백 제거하기
//
// 쉼표로 구분된 문자열을 나누고, 각 항목의 앞뒤 공백을 제거해서 출력해라.
//
// 예시 입력:
// apple, banana,   cat
//
// 예시 출력:
// apple
// banana
// cat
//
// 연습 포인트:
// - split(',')
// - trim()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: split(',') 후 각 item.trim()을 출력해라.

    for x in input.split(',') {
        println!("{}",x.trim()); 
    }
}

