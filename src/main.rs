fn sum(values: &[i32]) -> i32 {
	values.iter().sum()
}

fn scan_prices(prices: &[i32], threshold: i32) -> (usize, usize) {
	let mut skipped = 0;
	let mut total_matches = 0;
	for block in prices.chunks(2) {
		let min = block.iter().min();
		let max = block.iter().max();
		if let Some(&highest) = max {
			if highest <= 25 {
				skipped += 1;
				continue;
			}
		}

		let matches = block.iter().filter(|&&price| price > 25).count();
		total_matches += matches;
		println!("{:?} -> {} prezzi sopra 25", block, matches);
	}

	(total_matches, skipped)

}

fn main() {
	use arrow_array::{ArrayRef, Int32Array, RecordBatch};
	use std::sync::Arc;

	let prices: ArrayRef = Arc::new(Int32Array::from(vec![Some(10), None, Some(28)]));
	let batch = RecordBatch::try_from_iter([("price", prices)]).unwrap();
	
	println!("Righe: {}", batch.num_rows());
	println!("Schema: {:?}", batch.schema());
}

#[test]
fn sorted_layout_skips_more_blocks() {
    	let (sorted_matches, sorted_skipped) = scan_prices(&[10, 20, 28, 30], 25);
	let (mixed_matches, mixed_skipped) = scan_prices(&[10, 28, 20, 30], 25);

	assert_eq!(sorted_matches, 2);
	assert_eq!(mixed_matches, 2);
	assert_eq!(sorted_skipped, 1);
	assert_eq!(mixed_skipped, 0);
}
