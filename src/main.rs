use std::fs;
use std::path::PathBuf;
use clap::Parser;
use clap::CommandFactory;

#[derive(Parser, Debug)]
#[command(
    name = concat!(
        env!("BUILD_NAME"),
    ) ,
    version = concat!(
        env!("BUILD_VERSION"),
    ),
    author = concat!(
        env!("BUILD_AUTHOR"),
    ),
    about = concat!(
        env!("BUILD_ABOUT"),
    ),
    long_about = concat!(
        env!("BUILD_ABOUT"), "\n",
        "Program: ", env!("BUILD_NAME"), "\n",
        "Version: ", env!("BUILD_VERSION"), "\n",
        "Author: ", env!("BUILD_AUTHOR"), "\n",
        "Build Time: ", env!("BUILD_TIME"), "\n",
        "Build sHash:", env!("BUILD_SHASH"), "\n",
        "Build lHash:", env!("BUILD_LHASH"), "\n",
    ),
    after_help = env!("BUILD_COPYRIGHT"),
)]
struct Args {
    /// Input file path
    #[arg(short, long)]
    source: PathBuf,

    /// Output file path (optional, if not specified, use input filename)
    #[arg(short, long)]
    output: Option<PathBuf>,
}

struct BomEntry {
    item: String,
    quantity: String,
    designator: String,
    comment: String,
    footprint: String,
    supplier_part: String,
}

fn main() {
    // 解析命令行参数并处理错误
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(e) => {
            if e.use_stderr(){
                eprintln!("{}",e);
                //println!("Print help");
                Args::command().print_help().unwrap();
                std::process::exit(0); 
            }
            else {
                println!("{}",e);
                
                std::process::exit(0); // 返回0而不是错误代码
            }
            
        }
    };
    
    let source_file = &args.source;
    // 如果没有指定输出路径，则根据输入路径生成输出路径
    let output_file = if let Some(output_path) = args.output {
        ensure_xlsx_extension(&output_path)
    } else {
        generate_output_path(&source_file)
    };
    
    let output_file_str = output_file.to_string_lossy();
    
    // 读取输入文件
    let content = match fs::read_to_string(&source_file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading input file '{}': {}", source_file.display(), e);
            std::process::exit(0); // 返回0而不是错误代码
        }
    };
    
    // 解析BOM数据
    let (bom_data, headers) = parse_bom(&content);
    
    // 将数据写入XLSX文件
    if let Err(e) = write_to_xlsx(&bom_data, &headers, &output_file_str) {
        eprintln!("Error writing to xlsx file '{}': {}", output_file_str, e);
        std::process::exit(0); // 返回0而不是错误代码
    }
    
    println!("BOM data has been successfully converted to xlsx file: {}", output_file_str);
}

fn generate_output_path(input_path: &PathBuf) -> PathBuf {
    let mut output_path = input_path.clone();
    
    // 移除原扩展名，添加.xlsx扩展名
    if let Some(stem) = output_path.file_stem() {
        let new_name = format!("{}.xlsx", stem.to_string_lossy());
        output_path.set_file_name(new_name);
    } else {
        // 如果没有文件名（不太可能），则直接添加.xlsx
        output_path.set_extension("xlsx");
    }
    
    output_path
}

fn ensure_xlsx_extension(path: &PathBuf) -> PathBuf {
    let mut path = path.clone();
    if path.extension().map_or(true, |ext| ext != "xlsx") {
        path.set_extension("xlsx");
    }
    path
}

fn parse_bom(content: &str) -> (Vec<BomEntry>, Vec<String>) {
    let lines: Vec<&str> = content.lines().collect();
    
    // 找到BOM表格的开始位置 - 查找包含 "Bill Of Materials" 的行
    let mut start_index = 0;
    let mut headers = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if line.contains("Bill Of Materials") {
            // 跳过标题行，查找下一行有内容的行作为表头
            for j in (i + 1)..lines.len() {
                let header_line = lines[j].trim();
                if !header_line.is_empty() && !header_line.starts_with('_') {
                    let header_parts: Vec<&str> = header_line.split('\t').map(|s| s.trim()).collect();
                    // 过滤掉空的表头
                    headers = header_parts.iter()
                        .map(|s| s.trim_start_matches('\'').to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    start_index = j + 1; // 表头下一行开始是数据
                    break;
                }
            }
            break;
        }
    }
    
    // 如果没有找到 "Bill Of Materials"，报错退出
    if headers.is_empty() {
        eprintln!("Error: 'Bill Of Materials' marker not found, unable to parse BOM file");
        std::process::exit(0); // 返回0而不是错误代码
    }
    
    let mut bom_entries = Vec::new();
    
    // 解析BOM表格的每一行
    let mut i = start_index;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.is_empty() {
            i += 1;
            continue;
        }
        
        // 检查是否是下划线分隔行
        if line.starts_with('_') {
            i += 1;
            continue;
        }
        
        // 按制表符分割行
        let parts: Vec<&str> = line.split('\t').map(|s| s.trim()).collect();
        
        if parts.len() >= headers.len() {
            // 处理多行条目（当设计符跨多行时）
            let item = parts[0].to_string();
            let quantity = if parts.len() > 1 { parts[1].to_string() } else { "".to_string() };
            let mut designator = if parts.len() > 2 { parts[2].to_string() } else { "".to_string() };
            let comment = if parts.len() > 3 { parts[3].to_string() } else { "".to_string() };
            let footprint = if parts.len() > 4 { parts[4].to_string() } else { "".to_string() };
            let supplier_part = if parts.len() > 5 { parts[5].to_string() } else { "".to_string() };
            
            // 检查是否有续行 - 只检查下一行是否以空格或制表符开头，且第一列为空
            let mut next_line_index = i + 1;
            while next_line_index < lines.len() {
                let next_line = lines[next_line_index].trim();
                if next_line.is_empty() {
                    next_line_index += 1;
                    continue;
                }
                
                // 检查是否是续行：第一列为空或行以空格/制表符开头
                let next_parts: Vec<&str> = lines[next_line_index].split('\t').map(|s| s.trim()).collect();
                
                // 如果第一列非空，说明是新条目，停止续行处理
                if let Some(first_part) = next_parts.get(0) {
                    if !first_part.is_empty() {
                        break; // 第一列非空，这是新条目
                    }
                }
                
                // 这是续行，需要追加设计符
                // 检查第二列是否有内容
                if next_parts.len() > 1 && !next_parts[1].is_empty() {
                    // 添加第二列内容到设计符
                    if !next_parts[1].is_empty() {
                        designator.push_str(&format!(" {}", next_parts[1]));
                    }
                }
                
                // 检查第三列是否有内容
                if next_parts.len() > 2 && !next_parts[2].is_empty() {
                    if !next_parts[2].is_empty() {
                        designator.push_str(&format!(" {}", next_parts[2]));
                    }
                }
                
                next_line_index += 1;
            }
            
            // 更新i的位置
            i = next_line_index;
            
            // 不移除字段前的引号，保留Excel字符标识
            bom_entries.push(BomEntry {
                item,
                quantity,
                designator,
                comment,
                footprint,
                supplier_part,
            });
        } else {
            i += 1;
        }
    }
    
    (bom_entries, headers)
}

fn write_to_xlsx(bom_data: &[BomEntry], headers: &[String], output_file: &str) -> Result<(), Box<dyn std::error::Error>> {
    use umya_spreadsheet::*;
    use std::path::Path;

    // 创建新的工作簿
    let mut book = new_file();
    
    // 获取默认工作表并重命名
    let sheet = book.get_sheet_by_name_mut("Sheet1").unwrap();
    sheet.set_name("BOM");

    // 设置表头 - 使用从文件中读取的表头
    for (i, header) in headers.iter().enumerate() {
        book.get_sheet_by_name_mut("BOM")
            .unwrap()
            .get_cell_mut(((i + 1) as u32, 1 as u32))
            .set_value(header);
    }

    // 写入数据行
    for (row_index, entry) in bom_data.iter().enumerate() {
        let row = (row_index + 2) as u32; // 从第2行开始(第1行是表头)
        let sheet = book.get_sheet_by_name_mut("BOM").unwrap();
        
        sheet.get_cell_mut((1, row)).set_value(&entry.item);
        sheet.get_cell_mut((2, row)).set_value(&entry.quantity);
        sheet.get_cell_mut((3, row)).set_value(&entry.designator);
        sheet.get_cell_mut((4, row)).set_value(&entry.comment);
        sheet.get_cell_mut((5, row)).set_value(&entry.footprint);
        sheet.get_cell_mut((6, row)).set_value(&entry.supplier_part);
    }

    // 保存工作簿
    let path = Path::new(output_file);
    if let Err(e) = writer::xlsx::write(&book, path){
        // 尝试删除临时文件 (.xlsxtmp)
        let tmp_path = Path::new(output_file).with_extension("xlsxtmp");
        if tmp_path.exists() {
            if let Err(del_err) = std::fs::remove_file(&tmp_path) {
               eprint!("Unable to delete temporary file {}: {}",tmp_path.display(),del_err);
            }
        }
        return Err(e.into());
    }
    
    Ok(())
}



