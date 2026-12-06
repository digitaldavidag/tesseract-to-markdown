use std::fmt::Write;

use tesseract_to_markdown::{MarkdownOptions, tesseract_tsv_to_markdown};

const TSV_HEADER: &str = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n";

#[test]
fn preserves_recognized_numbers_at_the_start_of_a_line() {
    let rows = concat!(
        "1\t1\t0\t0\t0\t0\t0\t0\t640\t480\t-1\t\n",
        "5\t1\t1\t1\t1\t1\t32\t20\t64\t18\t95\t00073)\n",
        "5\t1\t1\t1\t1\t2\t102\t20\t78\t18\t95\tReference\n",
        "5\t1\t1\t1\t2\t1\t32\t51\t41\t18\t95\t420.\n",
        "5\t1\t1\t1\t2\t2\t77\t51\t20\t18\t95\t25\n",
        "5\t1\t1\t1\t2\t3\t104\t51\t31\t18\t95\tEUR\n",
        "5\t1\t1\t1\t3\t1\t32\t82\t22\t18\t95\t7.\n",
        "5\t1\t1\t1\t3\t2\t60\t82\t66\t18\t95\tChecklist\n",
    );

    let result =
        tesseract_tsv_to_markdown(&[TSV_HEADER, rows].concat(), &MarkdownOptions::default())
            .expect("synthetic TSV is valid");

    assert_eq!(
        result.markdown,
        "00073) Reference\n\n420. 25 EUR\n\n7. Checklist\n"
    );
}

#[test]
fn ignores_overprinted_punctuation_from_another_line_but_keeps_inline_punctuation() {
    let rows = concat!(
        "1\t1\t0\t0\t0\t0\t0\t0\t640\t480\t-1\t\n",
        "5\t1\t1\t1\t1\t1\t32\t20\t125\t22\t95\tTest invoice\n",
        "5\t1\t1\t1\t2\t1\t200\t60\t42\t22\t95\tCAD\n",
        "5\t1\t1\t1\t2\t2\t250\t60\t80\t22\t95\t924.61\n",
        "5\t1\t2\t1\t1\t1\t290\t78\t4\t4\t5\t,\n",
        "5\t1\t1\t1\t3\t1\t200\t130\t42\t22\t95\tCAD\n",
        "5\t1\t1\t1\t3\t2\t250\t130\t65\t22\t95\t18.26\n",
        "5\t1\t1\t1\t3\t3\t311\t148\t4\t4\t5\t,\n",
    );

    let result =
        tesseract_tsv_to_markdown(&[TSV_HEADER, rows].concat(), &MarkdownOptions::default())
            .expect("synthetic TSV is valid");

    assert_eq!(
        result.markdown,
        "Test invoice\n\nCAD 924.61\n\nCAD 18.26,\n"
    );
}

#[test]
fn overprinted_separator_does_not_create_a_table_row() {
    let rows = [
        ["Description", "Tax", "Amount"],
        ["Turnover", "9.0%", "15.90"],
        ["Commission", "3.0%", "65.40"],
        ["Payments", "2.0%", "96.67"],
        ["Total", "0.0%", "177.97"],
    ];
    let mut tsv = TSV_HEADER.to_owned();
    tsv.push_str("1\t1\t0\t0\t0\t0\t0\t0\t640\t480\t-1\t\n");
    for (row, cells) in rows.iter().enumerate() {
        let line = row + 1;
        let top = 30 + 35 * line;
        for (column, (text, left)) in cells.iter().zip([40, 175, 250]).enumerate() {
            let word = column + 1;
            let width = 11 * text.len();
            writeln!(
                tsv,
                "5\t1\t1\t1\t{line}\t{word}\t{left}\t{top}\t{width}\t20\t96\t{text}"
            )
            .expect("write synthetic word");
        }
    }
    tsv.push_str("5\t1\t2\t1\t1\t1\t280\t116\t4\t4\t5\t,\n");

    for min_confidence in [0.0, 50.0] {
        let options = MarkdownOptions {
            min_confidence,
            ..MarkdownOptions::default()
        };
        let result = tesseract_tsv_to_markdown(&tsv, &options).expect("synthetic TSV is valid");

        assert_eq!(result.stats.table_count, 1);
        assert_eq!(result.stats.line_count, rows.len());
        assert_eq!(result.stats.word_count, 15);
        assert!(result.markdown.contains("| Turnover | 9.0% | 15.90 |"));
    }
}
