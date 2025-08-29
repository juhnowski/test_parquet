use arrow::array::{Int32Array, StringArray, RecordBatch};
use arrow::datatypes::{Schema, Field, DataType};
use parquet::arrow::{arrow_reader::ParquetRecordBatchReaderBuilder, arrow_writer::ArrowWriter};
use parquet::file::properties::WriterProperties;
use std::fs::File;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Определяем схему
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new("name", DataType::Utf8, false),
    ]));

    // Создаём массивы данных
    let ids = Int32Array::from(vec![1, 2, 3]);
    let names = StringArray::from(vec!["Раз", "Два", "Три"]);

    // Создаём RecordBatch
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![Arc::new(ids), Arc::new(names)],
    )?;

    // Настройки для записи Parquet
    let props = WriterProperties::builder()
        .set_compression(parquet::basic::Compression::SNAPPY)
        .build();

    // Создаём файл и записываем данные
    let file = File::create("output.parquet")?;
    let mut writer = ArrowWriter::try_new(file, schema, Some(props))?;
    writer.write(&batch)?;
    writer.close()?;

    println!("Parquet file 'output.parquet' created successfully.");

    // Чтение Parquet файла
    let file = File::open("output.parquet")?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(file)?;
    let mut reader = builder.build()?;

    // Итерируемся по RecordBatch
    while let Some(batch) = reader.next() {
        let batch = batch?;
        println!("Schema: {:?}", batch.schema());
        println!("RecordBatch: {:?}", batch);
    }

    Ok(())
}
