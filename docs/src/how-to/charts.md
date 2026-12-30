# Show the rows of a database as a chart

A **Chart** draws the rows of a Dataset as lines, columns, bars, areas, a pie or a
donut. It is a component like the others: it needs no browser inside the program, and it
is the same on the desktop, on the web and on a phone.

It takes its values in one of two ways, and the rest of this page holds for both:

- **From a Dataset**: choose it in the Object Inspector, and the chart follows it.
- **From your code**: leave **Dataset** empty and
  [give it the values](#give-it-values-from-your-code). No database is needed.

## Put one on the form

1. Put a **Connection** and a **Dataset** on the form, as in
   [A form that reads a database](../tutorials/a-form-that-reads-a-database.md). A
   chart of totals usually comes from an **SQL** that adds them up:

   ```sql
   SELECT month, SUM(sales) AS sales, SUM(costs) AS costs
   FROM moves GROUP BY month ORDER BY month
   ```

2. In the palette, open **Data** and put a **Chart** on the form.
3. In the Object Inspector, choose the **Dataset**.
4. In **LabelField**, choose the field that names each point: `month`.
5. In **ValueFields**, write the fields with the values, separated by commas:
   `sales, costs`. Each one is a colour of the chart.

The designer shows the chart with the rows of the database. Before there are any it shows
sample values, so the shape is seen from the start.

## Choose how it looks

| To | Set |
|---|---|
| Change the drawing | **Kind**: `Line`, `Pie`, `Donut`, `Columns`, `Bars` or `Area` |
| Put the columns, bars or areas one on top of the other | **Stacked** = true |
| Write a title, and a smaller line under it | **Title** and **Subtitle** |
| Move the names of the colours, or take them away | **Legend** |
| Change the colours | **Palette**, as `#338ced, #e76624` |
| Write each value beside its point | **ShowValues** = true |
| Format the values | **ValueFormat**, as `#,##0.00`; empty writes them short, as `412K` |
| Show only the first rows | **MaxPoints** |
| Change the size of the hole of a donut | **HoleSize**, in per cent |
| Change the words of a donut and of the last slice | **TotalText** and **OtherText** |

A pie and a donut draw one field: the first of **ValueFields**. A slice is a part of a
whole, so rows with a negative value are left out. When there are more rows than colours in
**Palette**, or than **MaxPoints**, a last slice adds up the others.

## When the data changes

A chart with a Dataset follows it. A row that is saved, deleted or filtered changes the
drawing at once, with no code.

## Know which point was clicked

The mouse, or a finger, over a point shows its value. To do something with a click, write
the handler of **OnPointClick**. It is told the number of the series and the number of the
row, both from 0:

```rust,ignore
pub fn chart1_point_click(&mut self, series: usize, index: usize) {
    let month = &self.chart1.data.labels[index];
    let field = &self.chart1.data.series[series].name;
    self.label1.caption = format!("{field} of {month}");
}
```

## Give it values from your code

A chart with no Dataset draws what is in its `data`, and is drawn again whenever you
change it. One with a Dataset always draws the rows of the Dataset.

```rust,ignore
use crawrad_runtime::chart::ChartData;

self.chart1.data = ChartData::new(["Jan", "Feb", "Mar"])
    .with("Sales", [120.0, 180.0, 150.0])
    .with("Costs", [90.0, 110.0, 95.0]);
```
