pub mod crawl;
pub mod dns;
pub mod javascript;
pub mod endpoints;

use serde::{Serialize, Deserialize};

use crawl::PageCrawled;
use dns::DnsResolved;
use javascript::JsAnalysisDone;
use endpoints::EndpointDiscovered;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventPayload {
    PageCrawled(PageCrawled),
    DnsResolved(DnsResolved),
    JsAnalysisDone(JsAnalysisDone),
    EndpointDiscovered(EndpointDiscovered),
}