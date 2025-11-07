# 自动将orcad生成的BOM表转换成xlsl,嘉立创可直接识别
 - orcad生成的bom表转换为xlsx,不支持第一列为元件编号,元件编号可能有非常多行,第一列如果为元件编号,那么软件无法识别

## 使用方法
 - `./orcad_bom_to_xlsx.exe --input a.bom` ,输出`a.xlsx`
 - `./orcad_bom_to_xlsx.exe -i a.bom` ,输出`a.xlsx`