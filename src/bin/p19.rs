// p19. 쉼표로 split하기
//
// 쉼표로 구분된 문자열을 나눠서 한 줄씩 출력해라.
//
// 예시 입력:
// apple,banana,cat
//
// 예시 출력:
// apple
// banana
// cat
//
// 연습 포인트:
// - split(',')

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: split(',')로 나누고 각 항목을 한 줄씩 출력해라.
    input.trim().split(',').for_each(|s| println!("{s}")); 
}

