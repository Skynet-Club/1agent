//! One answer plan for a run: interaction mode, task profile, cognitive mode
//! and voice form. Runtime code calls this once instead of re-deciding the
//! same request in several places.

use crate::domain::{CognitiveMode, TaskRequest};
use crate::interaction_mode::{self, InteractionMode, InteractionModeDecision};
use crate::task_profile::{self, TaskProfileDecision};
use crate::voice::VoiceForm;
use crate::work_ledger::WorkLedger;

pub struct AnswerPlan {
    pub mode: CognitiveMode,
    pub interaction: InteractionModeDecision,
    pub fast_chat: bool,
    pub profile: TaskProfileDecision,
    pub voice_form: VoiceForm,
    pub tool_call_cap: Option<usize>,
}

impl AnswerPlan {
    pub fn new(
        request: &TaskRequest,
        work_ledger: &WorkLedger,
        resume_mode: Option<CognitiveMode>,
        requested_mode: Option<CognitiveMode>,
        fast_chat: bool,
    ) -> Self {
        let is_resume = resume_mode.is_some();
        let mode = resume_mode
            .or(requested_mode)
            .unwrap_or_else(|| crate::domain::infer_mode(request));
        let interaction = if is_resume {
            InteractionModeDecision::act("resume")
        } else if requested_mode == Some(CognitiveMode::Execute) {
            InteractionModeDecision::act("explicit execute mode")
        } else if fast_chat {
            InteractionModeDecision {
                mode: InteractionMode::Answer,
                confidence: 100,
                reasons: vec!["fast chat direct answer".into()],
            }
        } else {
            interaction_mode::classify(request, work_ledger)
        };
        let tool_call_cap = if interaction.mode == InteractionMode::Answer {
            Some(match request.budget.max_tool_calls {
                0 => 2,
                value => value.min(2),
            })
        } else {
            None
        };
        let fast_chat = fast_chat && interaction.mode != InteractionMode::Act;
        let profile = if fast_chat {
            TaskProfileDecision::direct_chat()
        } else {
            task_profile::classify(request)
        };
        let voice_form = VoiceForm::for_task(mode);
        Self {
            mode,
            interaction,
            fast_chat,
            profile,
            voice_form,
            tool_call_cap,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn request(objective: &str) -> TaskRequest {
        TaskRequest::from_objective(objective, PathBuf::from("."))
    }

    #[test]
    fn explanation_question_is_answer_with_answer_form() {
        let request = request("解释 Rust 的借用和生命周期");
        let plan = AnswerPlan::new(&request, &WorkLedger::default(), None, None, false);
        assert_eq!(plan.interaction.mode, InteractionMode::Answer);
        assert_eq!(plan.mode, CognitiveMode::DirectAnswer);
        assert_eq!(plan.voice_form, VoiceForm::Answer);
        assert_eq!(plan.tool_call_cap, Some(2));
    }

    #[test]
    fn explicit_change_stays_act() {
        let request = request("帮我修改这个文件");
        let plan = AnswerPlan::new(&request, &WorkLedger::default(), None, None, false);
        assert_eq!(plan.interaction.mode, InteractionMode::Act);
        assert!(!plan.fast_chat);
    }

    #[test]
    fn fast_chat_uses_direct_chat_profile_and_answer_form() {
        let request = request("你好");
        let plan = AnswerPlan::new(&request, &WorkLedger::default(), None, None, true);
        assert_eq!(plan.interaction.mode, InteractionMode::Answer);
        assert_eq!(plan.profile.profile, crate::task_profile::TaskProfile::Fast);
        assert!(plan.fast_chat);
        assert_eq!(plan.voice_form, VoiceForm::Answer);
    }

    #[test]
    fn explicit_execute_mode_forces_act_for_a_question() {
        let request = request("请你查看这个文档，还有哪些地方需要优化");
        let plan = AnswerPlan::new(
            &request,
            &WorkLedger::default(),
            None,
            Some(CognitiveMode::Execute),
            false,
        );
        assert_eq!(plan.mode, CognitiveMode::Execute);
        assert_eq!(plan.interaction.mode, InteractionMode::Act);
        assert_eq!(plan.tool_call_cap, None);
    }

    #[test]
    fn resume_forces_act() {
        let request = request("继续上次的任务");
        let plan = AnswerPlan::new(
            &request,
            &WorkLedger::default(),
            Some(CognitiveMode::Execute),
            None,
            false,
        );
        assert_eq!(plan.interaction.mode, InteractionMode::Act);
        assert_eq!(plan.mode, CognitiveMode::Execute);
        assert_eq!(plan.voice_form, VoiceForm::Execution);
    }
}
