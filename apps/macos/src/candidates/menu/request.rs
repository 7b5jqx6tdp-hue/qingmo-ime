//! 一次菜单请求；回调由当前输入会话生成，菜单关闭后再执行。
use qingjian_platform::candidate_menu::CandidateAction;
pub struct MenuRequest {
    pub actions: Vec<CandidateAction>,

    pub perform: Box<dyn Fn(CandidateAction)>,
}
