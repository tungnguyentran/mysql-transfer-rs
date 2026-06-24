use transfer_core::transfer::SchemaDiff;

#[test]
fn diff_partitions_tables() {
    let d = SchemaDiff {
        source: vec!["a".into(), "b".into(), "c".into()],
        dest: vec!["b".into(), "c".into(), "d".into()],
    };
    assert_eq!(d.source_only(), vec!["a".to_string()]);
    assert_eq!(d.dest_only(), vec!["d".to_string()]);
    assert_eq!(d.in_both(), vec!["b".to_string(), "c".to_string()]);
}
