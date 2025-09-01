use mysql::prelude::Queryable;
use mysql::*;
use rust_xlsxwriter::*;
use std::error::Error;
use std::time::Instant;

fn main() -> Result<(), Box<dyn Error>> {
    let start: Instant = Instant::now();

    let url: &'static str = "mysql://root:udIF7un9FFlBLOk0@finance-qa.oprm.evokelabs.io:5508/mifostenant-default";
    let pool: Pool = Pool::new(url)?;
    let mut conn: PooledConn = pool.get_conn()?;

    let query: &'static str = "SELECT * FROM `Loan amount details`";
    let stmt: Statement = conn.prep(query)?; // Prepare the statement
    let result: QueryResult<'_, '_, '_, Binary> = conn.exec_iter(stmt, ())?; // Get QueryResult
    let rows: Vec<Row> = result.map(|row_result: std::result::Result<Row, mysql::Error>| row_result.unwrap()).collect(); // Handle Result and collect Rows

    let mut workbook: Workbook = Workbook::new();
    let worksheet: &mut Worksheet = workbook.add_worksheet();

    // Get column names dynamically
    let columns: Vec<String> = rows[0]
        .columns()
        .iter()
        .map(|c: &Column| c.name_str().to_string())
        .collect::<Vec<String>>();
    for (col, header) in columns.iter().enumerate() {
        worksheet.write(0, col as u16, header)?;
    }

    // Write rows
    for (i, row) in rows.iter().enumerate() {
        for (col, column) in columns.iter().enumerate() {
            let value = row
                .get_opt::<i64, &str>(column.as_str())
                .map(|result| {
                    result.unwrap_or(i64::MIN).to_string() // Convert i64 to String, use "NULL" for errors
                })
                .unwrap_or_else(|| "NULL".into()); // Default to "NULL" if Option is None
            worksheet.write((i + 1) as u32, col as u16, value)?;
        }
    }

    workbook.save("loan_amount_details_rs.xlsx")?;

    let duration = start.elapsed();
    println!("Execution time: {:?}", duration);
    println!("Done! Check loan_amount_details_rs.xlsx");

    Ok(())
}
