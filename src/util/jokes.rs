/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

pub fn summon_marquaad() {
    //markiplier: stack, is &'static str
    let markiplier = "lord marquaad";

    //lord_marquaad: heap, is String
    let mut lord_marquaad = String::from("");
    for _ in 0..100 {
        lord_marquaad.push('e');
    }
    println!("{} says {}", markiplier, lord_marquaad);
}
