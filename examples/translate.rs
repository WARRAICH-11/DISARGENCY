fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let pack = args.next().unwrap();
    for text in args {
        println!(
            "{}",
            disargency::translate::translate(pack.as_ref(), &text)?
        );
    }
    Ok(())
}
