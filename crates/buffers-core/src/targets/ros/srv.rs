//! The call surface: a `.srv` per request/response method, and a manifest of
//! the topics the streaming ones publish.
//!
//! The manifest exists because ROS declares the topic-to-type binding in launch
//! files and in code, never in the IDL, so a schema-derived record of it exists
//! nowhere else.

use super::names::qualify;
use super::select::{allows, finish, first_line, srv_path};
use super::{Run, Topic};
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::emit::Buf;
use crate::gosort::sort_slice;
use crate::graph::{File, Method, Service};
use crate::naming::pascal;
use crate::options::Transport;
use crate::wellknown::WellKnown;

impl Run<'_> {
    /// Renders one `.srv` per call method, and records every publication for the
    /// topic manifest.
    pub(super) fn service(&mut self, f: &File, s: &Service) {
        for m in s.methods.iter().filter(|m| !m.skip && allows(&m.targets)) {
            match m.transport {
                Transport::Topic => {
                    self.topic(f, s, m);
                    continue;
                }
                Transport::Action => {
                    self.diags.push(Diagnostic {
                        rule: Rule::Target,
                        node: m.node.clone(),
                        message: "TRANSPORT_ACTION needs a goal, result and feedback payload, which is derivable only from an AIP-151 long-running method returning google.longrunning.Operation".into(),
                        hint: "return an Operation, or use TRANSPORT_CALL".into(),
                    });
                    continue;
                }
                _ => {}
            }
            if !s.ros_service {
                continue;
            }
            self.srv(f, s, m);
        }
    }

    /// Records one publication.
    fn topic(&mut self, f: &File, s: &Service, m: &Method) {
        let mut payload = "std_msgs/Empty".to_string();
        if let Some(out) = m
            .output
            .as_deref()
            .filter(|o| self.schema.message(o).is_some())
        {
            payload = qualify(&self.message_ros_name(out), &f.ros_package);
        }
        let prefix = format!("{}/", f.ros_package);
        let bare = payload.strip_prefix(prefix.as_str()).unwrap_or(&payload);
        self.topics.push(Topic {
            name: m.topic.clone(),
            type_name: format!("{}/{bare}", f.ros_package),
            service: s.name.clone(),
            method: m.name.clone(),
            doc: first_line(&m.doc).to_string(),
        });
    }

    /// Renders one `.srv` file. The request and response sections carry the
    /// input and output messages' fields inline, which is what a ROS caller
    /// expects; the wrapper messages are still emitted as `.msg` files.
    fn srv(&mut self, f: &File, s: &Service, m: &Method) {
        let mut b = self.head(&f.path);
        b.doc("#", &m.doc);
        if m.pattern != "Custom" {
            b.line(&format!("# AIP standard method: {}.", m.pattern));
        }
        b.line(&format!("# Generated from {}.{}.", s.name, m.name));
        b.line("");
        let input = m.input.as_deref().and_then(|n| self.schema.message(n));
        if let Some(input) = input {
            self.fields(&mut b, f, input);
        }
        // The separator is ROS .srv grammar: rosidl splits on a line of exactly
        // three dashes, and a .srv without one does not parse.
        b.line("---");
        let output = m.output.as_deref().and_then(|n| self.schema.message(n));
        if let Some(out) = output.filter(|o| o.well_known != WellKnown::Empty) {
            self.fields(&mut b, f, out);
        }
        self.sink(srv_path(&f.ros_package, &pascal(&m.ros_name)), finish(&b));
    }

    /// Records every publication as YAML.
    pub(super) fn manifest(&mut self) {
        if self.topics.is_empty() {
            return;
        }
        // gosort: Go's sort.Slice is not stable; two equal topic names may swap there.
        sort_slice(&mut self.topics, |a, b| a.name < b.name);
        let mut b: Buf = self.head("(every service in this run)");
        b.line("# Topics derived from server-streaming methods.");
        b.line("#");
        b.line("# ROS declares the topic-to-type binding in launch files and in code, never in");
        b.line("# the IDL, so this manifest is the only schema-derived record of it. It is also");
        b.line("# what eCAL publisher and subscriber generation will read: an eCAL channel and a");
        b.line("# ROS topic are the same idea under two names.");
        b.line("");
        b.line("topics:");
        b.indent();
        for t in &self.topics {
            b.line(&format!("- name: {}", go_quote(&t.name)));
            b.indent();
            b.line(&format!("type: {}", go_quote(&t.type_name)));
            b.line(&format!(
                "source: {}",
                go_quote(&format!("{}.{}", t.service, t.method))
            ));
            if !t.doc.is_empty() {
                b.line(&format!("doc: {}", go_quote(&t.doc)));
            }
            b.outdent();
        }
        b.outdent();
        let content = finish(&b);
        self.sink("topics.yaml".into(), content);
    }
}
