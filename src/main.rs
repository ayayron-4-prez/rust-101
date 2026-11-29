fn basics() {
	let signed_val_positive: i8 = 25;
	let signed_val_negative: i8 = -25;
	let unsigned_val: u8 = 25;

	let fx: f64 = 25.0; // Float.

	let boolean: bool = false; // Boolean.

	let letter: char = 'A'; // Char.
	let slice: &str = "Name"; // String slice.
	let owned: String = String::from( "Hello" ); // String.

	let empty: () = (); // Unit type.
}

fn compounds() {
	// ...
}

// Program entry.
fn main() {
	println! ( "Hello, World!" );

	basics();
	compounds();
}
