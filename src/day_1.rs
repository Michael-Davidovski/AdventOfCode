use std::{collections::HashMap};

use crate::fsystem;

pub fn execute(){
    let ids = fsystem::get_vec_of_u64_from_file("./day_1_data.txt".to_string());

    let most_common = get_3_cmpd_and_multiplyed_ids( &ids, (0u64, 0u64), |a, b|{a > b},);
    let least_common = get_3_cmpd_and_multiplyed_ids( &ids, (u64::MAX, u64::MAX), |a, b|{a < b},);
    println!("most common:      {}", most_common);
    println!("least common:     {}", least_common);
}

const NUMBER: usize = 3;

fn get_id_count_hashmap(ids: Vec<u64>) -> HashMap<u64, u64>{

    
    let mut id_count_map: HashMap<u64, u64> = HashMap::new();
    for id in ids.iter(){
        if let count = id_count_map.get(id).unwrap_or(&0u64) {
            id_count_map.insert(*id, *count +1);
        }
    }
    id_count_map
}

fn get_3_cmpd_and_multiplyed_ids<F>(ids: &Vec<u64>, default_cmp_value: (u64, u64), f: F) -> u64 
where F: Fn(u64, u64) -> bool {
    let mut id_count_map: HashMap<u64, u64> = get_id_count_hashmap(ids.clone());

    let result: u64 = (0..NUMBER).map(|_|{
        let mut cur_cmp_value: (u64, u64) = default_cmp_value;
        id_count_map.iter().for_each(|(id, count)| {
            if f(*count, cur_cmp_value.1){
                cur_cmp_value = (*id, *count);
            }
        });
        id_count_map.remove(&cur_cmp_value.0);
        cur_cmp_value.0
    }).product();
    result
}

// fn get_most_common(ids: Vec<u64>) ->u64{
//     let mut result: u64 = 1;
//     let mut id_count_map: HashMap<u64, u64> = get_id_count_hashmap(ids);
//     for i in 0..NUMBER{
//         let mut cur_most_common: (u64, u64) = (0u64, 0u64);
//         for (id, count) in id_count_map.iter(){
//             if *count > cur_most_common.1{
//                 cur_most_common = (*id, *count);
//             }
//         }
//         result *= cur_most_common.0;
//         id_count_map.remove(&cur_most_common.0);
//     }
//     result
// }

// fn get_least_common(ids: Vec<u64>) ->u64{
//     let mut result: u64 = 1;
//     let mut id_count_map: HashMap<u64, u64> = get_id_count_hashmap(ids);
//     for i in 0..NUMBER{
//         let mut cur_least_common: (u64, u64) = (u64::MAX, u64::MAX);
//         for (id, count) in id_count_map.iter(){
//             if *count < cur_least_common.1{
//                 cur_least_common = (*id, *count);
//             }
//         }
//         result *= cur_least_common.0;
//         id_count_map.remove(&cur_least_common.0);
//     }
//     result
// }