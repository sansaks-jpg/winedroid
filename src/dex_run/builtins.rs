use super::*;

mod third_party_runtime;

impl DexMethodId {
    fn matches_builtin_signature(
        &self,
        class_descriptor: &str,
        name: &str,
        proto_descriptor: &str,
    ) -> bool {
        self.name == name
            && self.class_descriptor == class_descriptor
            && self.proto.descriptor_is(proto_descriptor)
    }
}

impl DexProgram {
    // cite: art interpreter_common.h#DoInvoke, FindMethodToCall
    // cite: art class.cc#FindInterfaceMethod
    pub(super) fn invoke_builtin_method_from_class_hierarchy(
        &self,
        class_descriptor: &str,
        method: &DexMethodId,
        invocation: &DexInvocation,
    ) -> Result<Option<DexExecutionResult>> {
        let mut current = Some(class_descriptor.to_owned());
        let mut visited = smallvec::SmallVec::<[String; 8]>::new();
        let mut candidate: Option<DexMethodId> = None;

        while let Some(class_descriptor) = current {
            if visited.iter().any(|seen| seen == &class_descriptor) {
                return Err(WinedroidError::new(format!(
                    "builtin method receiver hierarchy contains a cycle\nclass: {class_descriptor}\nmethod: {}",
                    method.display_signature()
                )));
            }
            visited.push(class_descriptor.clone());

            if is_bootstrap_class_descriptor(&class_descriptor) {
                let target = candidate.get_or_insert_with(|| DexMethodId {
                    class_descriptor: String::new(),
                    name: method.name.clone(),
                    proto: method.proto.clone(),
                });
                target.class_descriptor.clear();
                target.class_descriptor.push_str(&class_descriptor);
                if let Some(result) = self.invoke_builtin_method(target, Some(invocation)) {
                    return Ok(Some(result));
                }
            }
            current = self.superclass_descriptor(&class_descriptor);
        }

        self.invoke_builtin_method_in_interfaces(&visited, method, invocation, 0, None, true)
    }

    #[cfg(test)]
    pub(super) fn invoke_builtin_method_in_hierarchy(
        &self,
        method: &DexMethodId,
        invocation: &DexInvocation,
    ) -> Option<DexExecutionResult> {
        self.invoke_builtin_method_in_hierarchy_at_depth(method, invocation, 0, None)
            .ok()
            .flatten()
    }

    // cite: art class.cc#FindInterfaceMethod
    pub(super) fn invoke_builtin_method_in_hierarchy_at_depth(
        &self,
        method: &DexMethodId,
        invocation: &DexInvocation,
        depth: usize,
        caller_class: Option<&str>,
    ) -> Result<Option<DexExecutionResult>> {
        let mut seed_classes = smallvec::SmallVec::<[String; 8]>::new();
        seed_classes.push(method.class_descriptor.clone());
        let mut current = self.superclass_descriptor(&method.class_descriptor);
        let mut candidate: Option<DexMethodId> = None;
        while let Some(class_descriptor) = current {
            if seed_classes.iter().any(|seen| seen == &class_descriptor) {
                break;
            }
            seed_classes.push(class_descriptor.clone());
            let target = candidate.get_or_insert_with(|| DexMethodId {
                class_descriptor: String::new(),
                name: method.name.clone(),
                proto: method.proto.clone(),
            });
            target.class_descriptor.clear();
            target.class_descriptor.push_str(&class_descriptor);
            if let Some(result) = self.invoke_registered_framework_method(
                target,
                Some(invocation),
                depth,
                caller_class,
            )? {
                return Ok(Some(result));
            }
            if let Some(result) = self.invoke_builtin_method(target, Some(invocation)) {
                return Ok(Some(result));
            }
            current = self.superclass_descriptor(&class_descriptor);
        }

        self.invoke_builtin_method_in_interfaces(
            &seed_classes,
            method,
            invocation,
            depth,
            caller_class,
            false,
        )
    }

    fn direct_interface_descriptors(
        &self,
        class_descriptor: &str,
    ) -> smallvec::SmallVec<[String; 4]> {
        let mut interfaces = smallvec::SmallVec::<[String; 4]>::new();
        for iface in
            crate::framework::vm::FrameworkVm::class_interface_descriptors(self, class_descriptor)
        {
            if !interfaces.iter().any(|existing| existing == &iface) {
                interfaces.push(iface);
            }
        }
        if let Some(reg_ifaces) =
            crate::framework::FrameworkRegistry::global().direct_interfaces(class_descriptor)
        {
            for iface in reg_ifaces {
                if !interfaces.iter().any(|existing| existing == iface) {
                    interfaces.push((*iface).to_owned());
                }
            }
        }
        interfaces
    }

    // cite: art class.cc#FindInterfaceMethod
    fn invoke_builtin_method_in_interfaces(
        &self,
        seed_classes: &[String],
        method: &DexMethodId,
        invocation: &DexInvocation,
        depth: usize,
        caller_class: Option<&str>,
        bootstrap_only: bool,
    ) -> Result<Option<DexExecutionResult>> {
        if method.name == "<init>" || invocation.kind == DexInvokeKind::Static {
            return Ok(None);
        }
        let mut queue = std::collections::VecDeque::<String>::new();
        let mut visited = smallvec::SmallVec::<[String; 8]>::new();
        for class_descriptor in seed_classes {
            for iface in self.direct_interface_descriptors(class_descriptor) {
                if !visited.iter().any(|seen| seen == &iface) {
                    visited.push(iface.clone());
                    queue.push_back(iface);
                }
            }
        }
        let mut candidate: Option<DexMethodId> = None;
        while let Some(iface) = queue.pop_front() {
            if !bootstrap_only || is_bootstrap_class_descriptor(&iface) {
                let target = candidate.get_or_insert_with(|| DexMethodId {
                    class_descriptor: String::new(),
                    name: method.name.clone(),
                    proto: method.proto.clone(),
                });
                target.class_descriptor.clear();
                target.class_descriptor.push_str(&iface);
                if let Some(result) = self.invoke_registered_framework_method(
                    target,
                    Some(invocation),
                    depth,
                    caller_class,
                )? {
                    return Ok(Some(result));
                }
                if let Some(result) = self.invoke_builtin_method(target, Some(invocation)) {
                    return Ok(Some(result));
                }
            }
            for parent_iface in self.direct_interface_descriptors(&iface) {
                if !visited.iter().any(|seen| seen == &parent_iface) {
                    visited.push(parent_iface.clone());
                    queue.push_back(parent_iface);
                }
            }
        }
        Ok(None)
    }

    const BUILTIN_FAMILIES: [fn(
        &DexProgram,
        &DexMethodId,
        Option<&DexInvocation>,
    ) -> Option<DexExecutionResult>; 1] = [DexProgram::invoke_third_party_runtime_builtin];

    pub(super) fn invoke_builtin_method(
        &self,
        method: &DexMethodId,
        invocation: Option<&DexInvocation>,
    ) -> Option<DexExecutionResult> {
        let method_metric_start = crate::method_metrics::start_timing();
        if let Ok(Some(result)) =
            self.invoke_registered_framework_method(method, invocation, 0, None)
        {
            crate::method_metrics::record_builtin_call_elapsed(method_metric_start);
            return Some(result);
        }
        self.invoke_third_party_runtime_builtin_hinted(None, method, invocation)
    }

    pub(super) fn invoke_third_party_runtime_builtin_hinted(
        &self,
        hint_key: Option<usize>,
        method: &DexMethodId,
        invocation: Option<&DexInvocation>,
    ) -> Option<DexExecutionResult> {
        let method_metric_start = crate::method_metrics::start_timing();
        if let Some(key) = hint_key {
            let hint = self.caches.borrow().builtin_family_hints.get(&key).copied();
            if let Some(family) = hint {
                if let Some(result) =
                    Self::BUILTIN_FAMILIES[family as usize](self, method, invocation)
                {
                    crate::method_metrics::record_builtin_call_elapsed(method_metric_start);
                    return Some(result);
                }
            }
        }
        for (index, family) in Self::BUILTIN_FAMILIES.iter().enumerate() {
            if let Some(result) = family(self, method, invocation) {
                if let Some(key) = hint_key {
                    self.caches
                        .borrow_mut()
                        .builtin_family_hints
                        .insert(key, index as u8);
                }
                crate::method_metrics::record_builtin_call_elapsed(method_metric_start);
                return Some(result);
            }
        }
        None
    }
}
