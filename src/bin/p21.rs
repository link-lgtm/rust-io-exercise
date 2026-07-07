// p21. 문자열 포함 여부 확인하기
//
// 입력 문자열이 "rust"를 포함하면 YES, 아니면 NO.
//
// 예시 입력:
// I love rust
//
// 예시 출력:
// YES
//
// 연습 포인트:
// - contains()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: contains("rust") 결과에 따라 YES 또는 NO를 출력해라.
    match input.contains("rust") { 
        true => {println!("YES");}, 
        false => {println!("NO");},
    }
}

