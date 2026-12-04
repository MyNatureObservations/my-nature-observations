use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

pub(super) const DOC: &str = r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Preserved synthetic journal"}]}]}"#;

pub(crate) fn fixture(root: &Path) -> (PathBuf, Vec<u8>, crate::storage_content::Proof) {
    let path = root.join("mno.sqlite");
    crate::database::create_current_database(&path).unwrap();
    let mut db = crate::database::open_existing(&path).unwrap();
    db.execute("INSERT INTO journal_entries VALUES ('entry','2026-11-11','Synthetic',?1,2,'created','updated')",[DOC]).unwrap();
    let image = root.join("original.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([20, 100, 80, 255]))
        .save(&image)
        .unwrap();
    let asset = crate::photographs::prepare(&image, "entry".into()).unwrap();
    asset.insert(&db).unwrap();
    let document = serde_json::json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Preserved synthetic journal"}]},{"type":"journalImage","attrs":{"nodeId":uuid::Uuid::new_v4().to_string(),"assetId":asset.asset_id,"placement":"left","size":"small","caption":"Synthetic","alt":"Green"}}]}).to_string();
    db.execute(
        "UPDATE journal_entries SET content_json=?1 WHERE id='entry'",
        [document],
    )
    .unwrap();
    let place = uuid::Uuid::new_v4().to_string();
    db.execute(
        "INSERT INTO places VALUES (?1,'Synthetic lake',59.33,18.07,1)",
        [&place],
    )
    .unwrap();
    db.execute(
        "INSERT INTO journal_places VALUES ('entry',?1,'Synthetic lake',59.33,18.07,1,1)",
        [&place],
    )
    .unwrap();
    let weather=serde_json::json!({"period":{"kind":"day","date":"2026-11-11"},"location":{"name":"Synthetic lake","coordinates":{"latitude":59.33,"longitude":18.07}},"temperatureC":7}).to_string();
    db.execute(
        "INSERT INTO journal_weather VALUES ('entry',1,?1,NULL,1)",
        [weather],
    )
    .unwrap();
    let proof = crate::storage_content::verify_v5(&mut db, &AtomicBool::new(false)).unwrap();
    db.close().unwrap();
    let bytes = fs::read(&path).unwrap();
    (path, bytes, proof)
}
