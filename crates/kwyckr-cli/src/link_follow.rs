use crate::given_follow::GivenFollow;
use crate::peer_link::PeerLink;
use crate::record_follow::RecordFollow;

pub enum LinkFollow {
    Record(RecordFollow),
    Given(GivenFollow),
}

impl LinkFollow {
    pub async fn next(&mut self, current: Option<&PeerLink>) -> Option<PeerLink> {
        match self {
            Self::Record(follow) => follow.next(current).await,
            Self::Given(follow) => follow.next(current).await,
        }
    }
}
