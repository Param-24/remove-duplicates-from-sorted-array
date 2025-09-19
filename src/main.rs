struct Solution;

impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        let mut expectedNums:Vec<i32> = Vec::new();
        for i in nums.iter() {
            if !expectedNums.contains(i) {
                expectedNums.push(*i);
            }
        }
        nums.clear();
        nums.append(&mut expectedNums);
        nums.len() as i32
    }
}

fn main() {
    println!("{:?}", Solution::remove_duplicates(&mut vec![0, 0, 1, 1, 1, 2, 2]));
}
