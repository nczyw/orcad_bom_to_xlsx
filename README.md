# 自动将orcad生成的BOM表转换成xlsl,嘉立创可直接识别
 - orcad生成的bom表转换为xlsx,不支持第一列为元件编号,元件编号可能有非常多行,第一列如果为元件编号,那么软件无法识别

## 使用方法
 - `orcad_bom_to_xlsx --source a.bom --output b.xlsx` , 输出`b.xlsl`
 - `orcad_bom_to_xlsx --source a.bom` , 输出`a.xlsl`
 - 可以使用短命令`-s`和`-o`