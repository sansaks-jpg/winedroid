use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Executor.java#Executor
// cite: libcore ExecutorService.java#ExecutorService
// cite: libcore Executors.java#Executors
// cite: libcore Future.java#Future
// cite: libcore RunnableFuture.java#RunnableFuture
// cite: libcore FutureTask.java#FutureTask
// cite: libcore ExecutionException.java#ExecutionException
// cite: libcore CancellationException.java#CancellationException
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Executor;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base HandlerExecutor.java#execute
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_post,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ExecutorService;",
        superclass: None,
        interfaces: &["Ljava/util/concurrent/Executor;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ThreadPoolExecutor.java#execute, submit
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
            MethodSpec {
                name: "shutdown",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ScheduledExecutorService;",
        superclass: None,
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ScheduledExecutorService.java#schedule, scheduleAtFixedRate, scheduleWithFixedDelay
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
            MethodSpec {
                name: "schedule",
                proto: "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;",
                handler: scheduled_executor_schedule_runnable,
            },
            MethodSpec {
                name: "scheduleAtFixedRate",
                proto: "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;",
                handler: scheduled_executor_schedule_periodic,
            },
            MethodSpec {
                name: "scheduleWithFixedDelay",
                proto: "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;",
                handler: scheduled_executor_schedule_periodic,
            },
            MethodSpec {
                name: "shutdown",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "shutdownNow",
                proto: "()Ljava/util/List;",
                handler: executor_shutdown_now,
            },
        ],
    },
    // cite: libcore ThreadFactory.java#ThreadFactory, newThread
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadFactory;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "newThread",
            proto: "(Ljava/lang/Runnable;)Ljava/lang/Thread;",
            handler: thread_factory_new_thread,
        }],
    },
    // cite: libcore ThreadPoolExecutor.java#ThreadPoolExecutor, prestartAllCoreThreads, setKeepAliveTime, allowCoreThreadTimeOut
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadPoolExecutor;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/RejectedExecutionHandler;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;Ljava/util/concurrent/RejectedExecutionHandler;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
            MethodSpec {
                name: "prestartAllCoreThreads",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "setKeepAliveTime",
                proto: "(JLjava/util/concurrent/TimeUnit;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "allowCoreThreadTimeOut",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "shutdown",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    // cite: libcore ScheduledThreadPoolExecutor.java#ScheduledThreadPoolExecutor
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ScheduledThreadPoolExecutor;",
        superclass: Some("Ljava/util/concurrent/ThreadPoolExecutor;"),
        interfaces: &["Ljava/util/concurrent/ScheduledExecutorService;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(ILjava/util/concurrent/ThreadFactory;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setKeepAliveTime",
                proto: "(JLjava/util/concurrent/TimeUnit;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "allowCoreThreadTimeOut",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
            MethodSpec {
                name: "schedule",
                proto: "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;",
                handler: scheduled_executor_schedule_runnable,
            },
            MethodSpec {
                name: "scheduleAtFixedRate",
                proto: "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;",
                handler: scheduled_executor_schedule_periodic,
            },
            MethodSpec {
                name: "scheduleWithFixedDelay",
                proto: "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;",
                handler: scheduled_executor_schedule_periodic,
            },
            MethodSpec {
                name: "shutdownNow",
                proto: "()Ljava/util/List;",
                handler: executor_shutdown_now,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Executors;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Executors.java#newFixedThreadPool, newCachedThreadPool, newSingleThreadExecutor, newSingleThreadScheduledExecutor, newScheduledThreadPool
            MethodSpec {
                name: "newFixedThreadPool",
                proto: "(I)Ljava/util/concurrent/ExecutorService;",
                handler: new_fixed_thread_pool,
            },
            MethodSpec {
                name: "newFixedThreadPool",
                proto: "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_fixed_thread_pool,
            },
            MethodSpec {
                name: "newCachedThreadPool",
                proto: "()Ljava/util/concurrent/ExecutorService;",
                handler: new_cached_thread_pool,
            },
            MethodSpec {
                name: "newCachedThreadPool",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_cached_thread_pool,
            },
            MethodSpec {
                name: "newSingleThreadExecutor",
                proto: "()Ljava/util/concurrent/ExecutorService;",
                handler: new_single_thread_executor,
            },
            MethodSpec {
                name: "newSingleThreadExecutor",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_single_thread_executor,
            },
            MethodSpec {
                name: "newSingleThreadScheduledExecutor",
                proto: "()Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_single_thread_scheduled_executor,
            },
            MethodSpec {
                name: "newSingleThreadScheduledExecutor",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_single_thread_scheduled_executor,
            },
            MethodSpec {
                name: "newScheduledThreadPool",
                proto: "(I)Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_scheduled_thread_pool,
            },
            MethodSpec {
                name: "newScheduledThreadPool",
                proto: "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_scheduled_thread_pool,
            },
            // cite: libcore Executors.java#defaultThreadFactory
            MethodSpec {
                name: "defaultThreadFactory",
                proto: "()Ljava/util/concurrent/ThreadFactory;",
                handler: default_thread_factory,
            },
            // cite: libcore Executors.java#unconfigurableExecutorService
            MethodSpec {
                name: "unconfigurableExecutorService",
                proto: "(Ljava/util/concurrent/ExecutorService;)Ljava/util/concurrent/ExecutorService;",
                handler: unconfigurable_executor_service,
            },
        ],
    },
    // cite: libcore RejectedExecutionHandler.java#RejectedExecutionHandler
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/RejectedExecutionHandler;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    // cite: libcore AbstractExecutorService.java#AbstractExecutorService
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/AbstractExecutorService;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    // cite: libcore ThreadPoolExecutor.java#DiscardPolicy
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadPoolExecutor$DiscardPolicy;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/RejectedExecutionHandler;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "rejectedExecution",
                proto: "(Ljava/lang/Runnable;Ljava/util/concurrent/ThreadPoolExecutor;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Future;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Future.java#get, cancel, isCancelled, isDone
            MethodSpec {
                name: "get",
                proto: "()Ljava/lang/Object;",
                handler: future_get,
            },
            MethodSpec {
                name: "cancel",
                proto: "(Z)Z",
                handler: future_cancel,
            },
            MethodSpec {
                name: "isCancelled",
                proto: "()Z",
                handler: future_task_is_cancelled,
            },
            MethodSpec {
                name: "isDone",
                proto: "()Z",
                handler: future_task_is_done,
            },
        ],
    },
    // cite: libcore ScheduledFuture.java#ScheduledFuture
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ScheduledFuture;",
        superclass: None,
        interfaces: &["Ljava/util/concurrent/Future;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/RunnableFuture;",
        superclass: None,
        interfaces: &["Ljava/lang/Runnable;", "Ljava/util/concurrent/Future;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/FutureTask;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/RunnableFuture;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore FutureTask.java#FutureTask, cancel, isCancelled, isDone, get, run
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/util/concurrent/Callable;)V",
                handler: future_task_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/Runnable;Ljava/lang/Object;)V",
                handler: future_task_init_runnable,
            },
            MethodSpec {
                name: "cancel",
                proto: "(Z)Z",
                handler: future_task_cancel,
            },
            MethodSpec {
                name: "isCancelled",
                proto: "()Z",
                handler: future_task_is_cancelled,
            },
            MethodSpec {
                name: "isDone",
                proto: "()Z",
                handler: future_task_is_done,
            },
            MethodSpec {
                name: "get",
                proto: "()Ljava/lang/Object;",
                handler: future_task_get,
            },
            MethodSpec {
                name: "run",
                proto: "()V",
                handler: future_task_run_method,
            },
        ],
    },
    // cite: libcore ScheduledThreadPoolExecutor.java#ScheduledFutureTask
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ScheduledThreadPoolExecutor$ScheduledFutureTask;",
        superclass: Some("Ljava/util/concurrent/FutureTask;"),
        interfaces: &["Ljava/util/concurrent/ScheduledFuture;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ExecutionException;",
        superclass: Some("Ljava/lang/Exception;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/CancellationException;",
        superclass: Some("Ljava/lang/IllegalStateException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS,
    },
];

fn executor_post(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().executor_execute(invocation).is_some() {
        return Ok(Some(DexExecutionResult::Void));
    }
    Ok(call
        .vm()
        .post_handler_runnable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn executor_service_execute(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .executor_execute(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn new_fixed_thread_pool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.is_empty() || args.len() > 2 {
        return Ok(None);
    }
    let DexValue::Int(thread_count) = args[0] else {
        return Ok(None);
    };
    if thread_count <= 0 {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Ljava/util/concurrent/ExecutorService;.fixed/{thread_count}"
        )),
    ))))
}

// cite: libcore Executors.java#newScheduledThreadPool
fn new_scheduled_thread_pool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.is_empty() || args.len() > 2 {
        return Ok(None);
    }
    let DexValue::Int(core_pool_size) = args[0] else {
        return Ok(None);
    };
    if core_pool_size < 0 {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Ljava/util/concurrent/ScheduledExecutorService;.scheduled/{core_pool_size}"
        )),
    ))))
}

fn new_cached_thread_pool(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ExecutorService;.cached"),
    ))))
}

fn new_single_thread_executor(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ExecutorService;.single"),
    ))))
}

fn new_single_thread_scheduled_executor(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ScheduledExecutorService;.single"),
    ))))
}

fn future_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let DexValue::Reference(reference) = &args[0] else {
        return Ok(None);
    };
    let Some(tag) = reference
        .strip_prefix("Lcom/google/common/util/concurrent/ListenableFuture;:workInfosByTag:")
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Ljava/util/List;:workInfosByTag:{tag}:empty")),
    ))))
}

fn future_task_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn future_task_init_runnable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_init_runnable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn future_task_cancel(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_cancel(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_is_cancelled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_is_cancelled(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_is_done(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_is_done(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(Some(call.vm().future_task_get(invocation, call.depth())?))
}

// cite: libcore Future.java#cancel
fn future_cancel(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_cancel(invocation)
        .map(DexExecutionResult::Int))
}

// cite: libcore FutureTask.java#run
fn future_task_run_method(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let result = call.vm().future_task_run_inline(invocation, call.depth())?;
    Ok(Some(result))
}

// cite: libcore ScheduledThreadPoolExecutor.java#schedule
fn scheduled_executor_schedule_runnable(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (executor, runnable, delay, unit) = match args {
        [executor, runnable, DexValue::Long(delay), DexValue::Long(_), unit] => {
            (executor.clone(), runnable.clone(), *delay, unit.clone())
        }
        [executor, runnable, DexValue::Long(delay), unit] => {
            (executor.clone(), runnable.clone(), *delay, unit.clone())
        }
        _ => return Ok(None),
    };
    if matches!(runnable, DexValue::Null | DexValue::Int(0)) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let delay_ms = (super::time_unit::duration_to_nanos(delay.max(0), &unit) / 1_000_000).max(0);
    let task = allocate_scheduled_future_task(call, &executor, runnable, delay_ms, 0);
    Ok(Some(DexExecutionResult::Value(task)))
}

// cite: libcore ScheduledThreadPoolExecutor.java#scheduleAtFixedRate, scheduleWithFixedDelay
fn scheduled_executor_schedule_periodic(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (executor, runnable, initial_delay, period, unit) = match args {
        [executor, runnable, DexValue::Long(initial), DexValue::Long(_), DexValue::Long(period), DexValue::Long(_), unit] => {
            (
                executor.clone(),
                runnable.clone(),
                *initial,
                *period,
                unit.clone(),
            )
        }
        [executor, runnable, DexValue::Long(initial), DexValue::Long(period), unit] => (
            executor.clone(),
            runnable.clone(),
            *initial,
            *period,
            unit.clone(),
        ),
        _ => return Ok(None),
    };
    if matches!(runnable, DexValue::Null | DexValue::Int(0)) {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    if period <= 0 {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let initial_ms =
        (super::time_unit::duration_to_nanos(initial_delay.max(0), &unit) / 1_000_000).max(0);
    let period_ms = (super::time_unit::duration_to_nanos(period, &unit) / 1_000_000).max(1);
    let task = allocate_scheduled_future_task(call, &executor, runnable, initial_ms, period_ms);
    Ok(Some(DexExecutionResult::Value(task)))
}

fn allocate_scheduled_future_task(
    call: &mut FrameworkCall<'_>,
    executor: &DexValue,
    runnable: DexValue,
    initial_delay_ms: i64,
    period_ms: i64,
) -> DexValue {
    let executor_key = call.value_identity_key(executor);
    let task = call.alloc_object(
        "Ljava/util/concurrent/ScheduledThreadPoolExecutor$ScheduledFutureTask;",
    );
    call.write_field(
        &task,
        &crate::framework::android::os::impls::future_task_runnable_field(),
        runnable,
    );
    call.write_field(
        &task,
        &crate::framework::android::os::impls::future_task_runnable_result_field(),
        DexValue::Null,
    );
    call.write_field(
        &task,
        &crate::framework::android::os::impls::scheduled_future_period_field(),
        DexValue::Long(period_ms),
    );
    call.write_field(
        &task,
        &crate::framework::android::os::impls::scheduled_future_executor_key_field(),
        DexValue::String(Rc::from(executor_key.as_str())),
    );
    call.vm()
        .vm_post_handler_runnable(executor_key, task.clone(), initial_delay_ms, false);
    task
}

// cite: libcore ThreadPoolExecutor.java#shutdownNow
fn executor_shutdown_now(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(executor) = call.arg(0) {
        let key = call.value_identity_key(executor);
        call.vm().remove_handler_runnables(&key, None);
    }
    let empty_list = call.alloc_object("Ljava/util/ArrayList;");
    Ok(Some(DexExecutionResult::Value(empty_list)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn default_thread_factory(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ThreadFactory;.default"),
    ))))
}

// cite: libcore Executors.java#unconfigurableExecutorService
fn unconfigurable_executor_service(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(executor) = call.arg(0) else {
        return Ok(None);
    };
    if matches!(executor, DexValue::Null | DexValue::Int(0)) {
        let exception = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(exception)));
    }
    Ok(Some(DexExecutionResult::Value(executor.clone())))
}

// cite: libcore Executors.java#DefaultThreadFactory
fn thread_factory_new_thread(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_, runnable]) = call.args() else {
        return Ok(None);
    };
    let runnable = runnable.clone();
    let thread = call.alloc_object("Ljava/lang/Thread;");
    call.write_field(
        &thread,
        &crate::dex::DexFieldId {
            class_descriptor: "Ljava/lang/Thread;".to_owned(),
            name: "target".to_owned(),
            type_descriptor: "Ljava/lang/Runnable;".to_owned(),
        },
        runnable,
    );
    Ok(Some(DexExecutionResult::Value(thread)))
}

// cite: libcore AbstractExecutorService.java#submit
fn executor_service_submit_runnable(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([_, runnable]) = call.args() else {
        return Ok(None);
    };
    let runnable = runnable.clone();
    let task = call.alloc_object("Ljava/util/concurrent/FutureTask;");
    let init_inv = crate::dex_interpreter::DexInvocation {
        kind: crate::dex_interpreter::DexInvokeKind::Direct,
        range: false,
        method_index: 0,
        argument_registers: smallvec::SmallVec::new(),
        arguments: smallvec::smallvec![task.clone(), runnable.clone(), DexValue::Null],
    };
    let _ = call.vm().future_task_init_runnable(&init_inv);
    call.vm()
        .vm_post_handler_runnable("android.os.Handler:main".to_owned(), runnable, 0, false);
    Ok(Some(DexExecutionResult::Value(task)))
}

// cite: libcore AbstractExecutorService.java#submit
fn executor_service_submit_callable(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([_, callable]) = call.args() else {
        return Ok(None);
    };
    let callable = callable.clone();
    let task = call.alloc_object("Ljava/util/concurrent/FutureTask;");
    let init_inv = crate::dex_interpreter::DexInvocation {
        kind: crate::dex_interpreter::DexInvokeKind::Direct,
        range: false,
        method_index: 0,
        argument_registers: smallvec::SmallVec::new(),
        arguments: smallvec::smallvec![task.clone(), callable],
    };
    let _ = call.vm().future_task_init(&init_inv);
    Ok(Some(DexExecutionResult::Value(task)))
}
