use tesseract_to_markdown::{MarkdownOptions, tesseract_tsv_to_markdown};

#[test]
fn preserves_recognized_numbers_at_the_start_of_a_line() {
    let tsv = concat!(
        "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n",
        "1\t1\t0\t0\t0\t0\t0\t0\t640\t480\t-1\t\n",
        "5\t1\t1\t1\t1\t1\t32\t20\t64\t18\t95\t00073)\n",
        "5\t1\t1\t1\t1\t2\t102\t20\t78\t18\t95\tReference\n",
        "5\t1\t1\t1\t2\t1\t32\t51\t41\t18\t95\t420.\n",
        "5\t1\t1\t1\t2\t2\t77\t51\t20\t18\t95\t25\n",
        "5\t1\t1\t1\t2\t3\t104\t51\t31\t18\t95\tEUR\n",
        "5\t1\t1\t1\t3\t1\t32\t82\t22\t18\t95\t7.\n",
        "5\t1\t1\t1\t3\t2\t60\t82\t66\t18\t95\tChecklist\n",
    );

    let result = tesseract_tsv_to_markdown(tsv, &MarkdownOptions::default())
        .expect("synthetic TSV is valid");

    assert_eq!(
        result.markdown,
        "00073) Reference\n\n420. 25 EUR\n\n7. Checklist\n"
    );
}
