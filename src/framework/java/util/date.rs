use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::text::date_format::date_millis_field;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_PUBLIC,
};

// cite: libcore Date.java#Date
// cite: libcore Calendar.java#Calendar
// cite: libcore Random.java#Random
// cite: libcore ThreadLocalRandom.java#ThreadLocalRandom
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/Date;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/io/Serializable;",
            "Ljava/lang/Cloneable;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Date.java#Date
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: date_init_now,
            },
            MethodSpec {
                name: "<init>",
                proto: "(J)V",
                handler: date_init_millis,
            },
            // cite: libcore Date.java#getTime, setTime
            MethodSpec {
                name: "getTime",
                proto: "()J",
                handler: date_get_time,
            },
            MethodSpec {
                name: "setTime",
                proto: "(J)V",
                handler: date_init_millis,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Calendar;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/io/Serializable;",
            "Ljava/lang/Cloneable;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Calendar.java#getInstance, get, setTime, setTimeInMillis, getTimeInMillis
            MethodSpec {
                name: "getInstance",
                proto: "()Ljava/util/Calendar;",
                handler: calendar_get_instance,
            },
            MethodSpec {
                name: "get",
                proto: "(I)I",
                handler: calendar_get,
            },
            MethodSpec {
                name: "setTime",
                proto: "(Ljava/util/Date;)V",
                handler: calendar_set_time,
            },
            MethodSpec {
                name: "setTimeInMillis",
                proto: "(J)V",
                handler: calendar_set_time_in_millis,
            },
            MethodSpec {
                name: "getTimeInMillis",
                proto: "()J",
                handler: calendar_get_time_in_millis,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Random;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Random.java#Random
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: random_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(J)V",
                handler: random_init,
            },
            // cite: libcore Random.java#nextInt, nextFloat, nextDouble, nextBoolean, next
            MethodSpec {
                name: "nextInt",
                proto: "()I",
                handler: random_next_unbounded_int,
            },
            MethodSpec {
                name: "nextInt",
                proto: "(I)I",
                handler: random_next_int,
            },
            MethodSpec {
                name: "nextFloat",
                proto: "()F",
                handler: random_next_float,
            },
            MethodSpec {
                name: "nextDouble",
                proto: "()D",
                handler: random_next_double,
            },
            MethodSpec {
                name: "nextBoolean",
                proto: "()Z",
                handler: random_next_boolean,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadLocalRandom;",
        superclass: Some("Ljava/util/Random;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ThreadLocalRandom.java#current
            MethodSpec {
                name: "current",
                proto: "()Ljava/util/concurrent/ThreadLocalRandom;",
                handler: thread_local_random_current,
            },
        ],
    },
];

fn date_init_now(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let millis = call.vm().current_wall_clock_millis();
    if !call.write_field(receiver, &date_millis_field(), DexValue::Long(millis)) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn date_init_millis(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let Some(DexValue::Long(millis)) = call.arg(1) else {
        return Ok(None);
    };
    if !call.write_field(receiver, &date_millis_field(), DexValue::Long(*millis)) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn date_get_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let Some(DexValue::Long(millis)) = call.read_field(receiver, &date_millis_field()) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(millis))))
}

fn calendar_get_instance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let cal = DexValue::Reference(Rc::from("Ljava/util/Calendar;.bootstrap"));
    let now = call.vm().current_wall_clock_millis();
    call.write_field(&cal, &date_millis_field(), DexValue::Long(now));
    Ok(Some(DexExecutionResult::Value(cal)))
}

// cite: libcore Calendar.java#setTime
fn calendar_set_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([cal, date]) = call.args() else {
        return Ok(None);
    };
    let (cal, date) = (cal.clone(), date.clone());
    if matches!(date, DexValue::Null | DexValue::Int(0)) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let millis = match call.read_field(&date, &date_millis_field()) {
        Some(DexValue::Long(m)) => m,
        _ => call.vm().current_wall_clock_millis(),
    };
    call.write_field(&cal, &date_millis_field(), DexValue::Long(millis));
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore Calendar.java#setTimeInMillis
fn calendar_set_time_in_millis(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(cal) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let Some(DexValue::Long(millis)) = call.arg(1) else {
        return Ok(None);
    };
    call.write_field(&cal, &date_millis_field(), DexValue::Long(*millis));
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore Calendar.java#getTimeInMillis
fn calendar_get_time_in_millis(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(cal) = call.arg(0) else {
        return Ok(None);
    };
    let millis = match call.read_field(cal, &date_millis_field()) {
        Some(DexValue::Long(m)) => m,
        _ => call.vm().current_wall_clock_millis(),
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(millis))))
}

fn unix_days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

#[cfg(windows)]
fn local_offset_secs_and_dst_ms(unix_secs: i64) -> (i64, i32) {
    #[repr(C)]
    struct CrtTm {
        tm_sec: i32,
        tm_min: i32,
        tm_hour: i32,
        tm_mday: i32,
        tm_mon: i32,
        tm_year: i32,
        tm_wday: i32,
        tm_yday: i32,
        tm_isdst: i32,
    }
    extern "C" {
        fn _localtime64_s(tm: *mut CrtTm, timer: *const i64) -> i32;
    }
    let mut tm = CrtTm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
    };
    let rc = unsafe { _localtime64_s(&mut tm, &unix_secs) };
    if rc != 0 {
        return (0, 0);
    }
    let local_days = unix_days_from_civil(
        i64::from(tm.tm_year) + 1900,
        i64::from(tm.tm_mon) + 1,
        i64::from(tm.tm_mday),
    );
    let local_secs = local_days * 86_400
        + i64::from(tm.tm_hour) * 3600
        + i64::from(tm.tm_min) * 60
        + i64::from(tm.tm_sec);
    let dst_ms = if tm.tm_isdst > 0 { 3_600_000 } else { 0 };
    (local_secs - unix_secs, dst_ms)
}

#[cfg(unix)]
fn local_offset_secs_and_dst_ms(unix_secs: i64) -> (i64, i32) {
    let t = unix_secs as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ptr = unsafe { libc::localtime_r(&t, &mut tm) };
    if ptr.is_null() {
        return (0, 0);
    }
    let dst_ms = if tm.tm_isdst > 0 { 3_600_000 } else { 0 };
    (tm.tm_gmtoff as i64, dst_ms)
}

#[cfg(not(any(windows, unix)))]
fn local_offset_secs_and_dst_ms(_unix_secs: i64) -> (i64, i32) {
    (0, 0)
}

fn civil_from_unix_days(z: i64) -> (i32, i32, i32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as i32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as i32;
    let year = (if m <= 2 { y + 1 } else { y }) as i32;
    (year, m - 1, d)
}

// cite: libcore Calendar.java#get, YEAR, MONTH, DAY_OF_MONTH, DAY_OF_WEEK, HOUR, HOUR_OF_DAY, MINUTE, SECOND, MILLISECOND, ZONE_OFFSET, DST_OFFSET
fn calendar_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(field) = args[1] else {
        return Ok(None);
    };
    let millis = match call.read_field(&args[0], &date_millis_field()) {
        Some(DexValue::Long(m)) => m,
        _ => call.vm().current_wall_clock_millis(),
    };
    let utc_secs = millis.div_euclid(1000);
    let ms = millis.rem_euclid(1000) as i32;
    let (offset_secs, dst_ms) = local_offset_secs_and_dst_ms(utc_secs);
    let local_secs = utc_secs.saturating_add(offset_secs);
    let days = local_secs.div_euclid(86_400);
    let sec_of_day = local_secs.rem_euclid(86_400);
    let hour_of_day = (sec_of_day / 3600) as i32;
    let minute = ((sec_of_day % 3600) / 60) as i32;
    let second = (sec_of_day % 60) as i32;
    let (year, month, day_of_month) = civil_from_unix_days(days);
    let day_of_week = ((days + 4).rem_euclid(7) + 1) as i32;
    let zone_offset_ms = ((offset_secs * 1000) as i32).saturating_sub(dst_ms);
    let val = match field {
        1 => year,
        2 => month,
        5 => day_of_month,
        7 => day_of_week,
        9 => i32::from(hour_of_day >= 12),
        10 => hour_of_day % 12,
        11 => hour_of_day,
        12 => minute,
        13 => second,
        14 => ms,
        15 => zone_offset_ms,
        16 => dst_ms,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Int(val)))
}

fn random_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.vm().initialize_random(invocation)?.is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn random_next_unbounded_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .random_next_unbounded_int(invocation)?
        .map(DexExecutionResult::Int))
}

fn random_next_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .random_next_int(invocation)?
        .map(DexExecutionResult::Int))
}

fn random_next_u24(call: &mut FrameworkCall<'_>, receiver: &DexValue) -> u32 {
    let key = call.value_identity_key(receiver);
    let mut collections = call.collections_mut();
    let seed = collections
        .random_seeds
        .entry(key)
        .or_insert(0x5DEECE66Du64 as i64);
    let next = ((*seed as u64).wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & ((1u64 << 48) - 1);
    *seed = next as i64;
    (next >> 24) as u32
}

// cite: libcore Random.java#nextFloat
fn random_next_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let bits = random_next_u24(call, &receiver);
    let val = (bits as f32) / ((1u32 << 24) as f32);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(val))))
}

// cite: libcore Random.java#nextDouble
fn random_next_double(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let hi = u64::from(random_next_u24(call, &receiver));
    let lo = u64::from(random_next_u24(call, &receiver));
    let val = (((hi << 24) | lo) as f64) / ((1u64 << 48) as f64);
    Ok(Some(DexExecutionResult::Value(DexValue::Long(
        val.to_bits() as i64,
    ))))
}

// cite: libcore Random.java#nextBoolean
fn random_next_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let bit = (random_next_u24(call, &receiver) & 1) as i32;
    Ok(Some(DexExecutionResult::Int(bit)))
}

fn thread_local_random_current(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/Random;.bootstrap"),
    ))))
}
