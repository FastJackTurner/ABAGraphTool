use plotters::prelude::*;
// use plotters_arrows::{TriangleArrow};
use std::fs::File;
use serde::Deserialize;


#[derive(Debug, Deserialize)]
struct Coords {
    session:f32,
    data:f32
}

pub fn sort_vec(vect: &mut Vec<(f32, f32)>) /*-> Vec<Vec<(f32,f32)>>*/ {
    let mut vect2 = vect.clone();
    let mut vv:Vec<Vec<(f32,f32)>> = vec![];
    let pcls:Vec<_> = vect.iter_mut().filter(|x| x.0.fract() !=0.0 ).collect();
    println!("pcls: {:#?}", pcls);

    for i in 0..=pcls.len() {
         vv.push(Vec::new());
    }

    println!("{:?}", vv); 

    for pcl in pcls{
        println!("{:#?}", vect2.iter().find(|x| x.0 == pcl.0 ));
    }

    /* for x in vect2 {
        for i in 0..pcls.len(){
            if i == 0 {
                vv[i].push(x);
                println!("ran number{}", i)
            }else if i > 0 &&x.0 < pcls[i].0 && x.0 > pcls[i-1].0 {
                vv[i].push(x);
            }
        }
    } */

    println!("VV is: {:?}", vv);
 
   // println!("pcl len is: {:?}", pcls.len())
}

pub fn make_graph(xlabel: &str, ylabel: &str, title:&str, file_path:&str) -> Result<(), Box<dyn std::error::Error>> {
    // let y = "behavior name";
    // let x = "session number";
    // let title = "Behavior line graph";
    // let series: Vec<Vec<(f32, f32)>> = vec![vec![(4.0, 3.5), (3.5, 10.0), (5.0, 4.5), (6.0, 5.5) ],vec![(1.0, 1.0),(5.5, 10.0), (2.0, 2.0), (3.0, 6.0)]];
    
    let mut coord_vec: Vec<Coords> = vec![];
    let mut coord_series:Vec<(f32, f32)> = vec![];
    let file = File::open(file_path).unwrap();
    let mut rdr = csv::ReaderBuilder::new()
    .from_reader(file);
    for result in rdr.deserialize(){
        let record:Coords = result?;
coord_vec.push(record);       
    }
    // println!("{:?}", coord_vec);
    for coord in coord_vec {
        let xy = (coord.session, coord.data);
        coord_series.push(xy);
    }
    // println!("LOOK HERE {:?}", coord_series);
    // series.push(coord_series);
    sort_vec(&mut coord_series);

    let series = vec![coord_series];
    draw_line_chart(xlabel, ylabel, title, series )
}

fn draw_line_chart(
    xlabel: &str,
    ylabel: &str,
    title: &str,
    series: Vec<Vec<(f32, f32)>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("plotters-doc-data/5.png", (1280, 920)).into_drawing_area();
    let mut x = vec![];
    let mut y = vec![];
    let series2 = series.clone();
let mut pcl = vec![];
let mut graph_series:Vec<Vec<(f32, f32)>> = vec![];
//we need to split up the vectors into an x and y vec for building the cartesian plane
// we also need to make a vector of phase change lines     
// series is still used for graphing
        for vec in series2 {
     for tuple in vec {
         if tuple.0.fract() > 0.0 {
             pcl.push(vec![(tuple.0.clone(), 0.0)/*, (tuple.0, 10.0)*/]);
         };
         x.push(tuple.0);
         y.push(tuple.1);
         if x.len() > 1 {
             if x[0] > x[1] {
                 x.remove(1)
             } else {x.remove(0)
             };
         }
         if y.len() > 1 {
             if y[0] > y[1] {
                 y.remove(1)
             } else {
                 y.remove(0)
             };
         }
         }
     };
     println!("{:?}, {:?}", x, y);
     if x[0] > 1.0 {
  x = x.into_iter().filter(|num| num.trunc() != 0.0).collect();
  }
  if y[0] > 1.0 {
  y = y.into_iter().filter(|num| num.trunc() != 0.0).collect();
  }
y[0] = y[0] + y[0] * 0.25;

let mut splicers = vec![];

for vec in &pcl {
    for array in vec {
  let splicer = array.0.clone().trunc();
  splicers.push(splicer);
  }
}
println!("splicers: {:?}", splicers);

// make the final vector which is used to for graphing the lines
println!("before: {:?}", series);
 for vec in series {
     let mut vector:Vec<(f32,f32)> = vec![];
     for item in vec{
     if item.0.fract() == 0.0  {
         vector.push(item);
     }
 } graph_series.push(vector); }
println!("after: {:?}", graph_series);
    
//build a vec to splice graph_series to prevent data path from intersecting with a phase change line


     let x_mod = pcl.len();
    let mut x_axes = 1;
    for vec in &graph_series{
        let len = vec.len();
        x_axes += len;
    }
      println!("x_mod: {}, x_axes{}", x_mod, x_axes);
    println!("X axis max: {:?}", x);
    println!("Y axis max: {:?}", y);
    println!("phase change lines: {:?}", pcl);
    let _ = root.fill(&WHITE);
    let root = root.margin(10, 10, 10, 10);
    // After this point, we should be able to construct a chart context
    let mut chart = ChartBuilder::on(&root)
        // Set the caption of the chart
        .caption(title, ("times-new-roman", 40).into_font())
        // Set the size of the label region
        .x_label_area_size(40)
        .y_label_area_size(60)
        //need to parameterize x[0], perhaps by function overloading
        .build_cartesian_2d(0f32..x[0], 0f32..y[0])?;

    chart
        .configure_mesh()
        .disable_x_mesh()
        .disable_y_mesh()
        // .set_tick_mark_size(LabelAreaPosition::Left, -1)
        .x_max_light_lines(0)
        .y_max_light_lines(0)
        //NOTE these need to be parameterized, somehow
        .x_labels(x_mod + x_axes)
        .y_labels(14)
        .x_desc(xlabel)
        .y_desc(ylabel)
        .x_label_formatter(&|x| format!("{:.0}", x))
        .y_label_formatter(&|x| format!("{:.2}", x))
        .draw()?;
    //Phase Change Lines
    for mut phase in pcl {
        let mut phase2 = phase.clone();
        let x = (phase[0].0.clone(), y[0].clone());
        phase.insert(0, x);
        phase2[0].1 = y[0].clone();
        println!("{:?}", phase2);
    chart.draw_series(LineSeries::new(phase, &BLACK))?;
    chart.draw_series(PointSeries::of_element(
      phase2,
            
        0,
        &BLACK,
                &|c, s, st| {
            return EmptyElement::at(c)    // We want to construct a composed element on-the-fly
            + Circle::new((0,0),s, st.filled()) // At this point, the new pixel coordinate is established
                                                + Text::new(format!("phase change line"), (18, 0), ("sans-serif", 20).into_font().transform(FontTransform::Rotate90));
        },
    ))?;
    };

    for every in graph_series {
    chart.draw_series(LineSeries::new(every.clone(), &BLACK))?;
    chart.draw_series(PointSeries::of_element(
every,
        2,
        &BLACK,
        &|c, s, st| {
            return EmptyElement::at(c)    // We want to construct a composed element on-the-fly
           + Circle::new((0,0),s,st.filled()) // At this point, the new pixel coordinate is established
           // + TriangleArrow::new((0,10), (s, s) , &RED)
                                                // + Text::new(format!("{:?}", c), (10, 0), ("sans-serif", 10).into_font());
        },
    ))?;
    }
    root.present()?;
    Ok(())
}
