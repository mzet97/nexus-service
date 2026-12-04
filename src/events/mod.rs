use laravel::event::Event;

#[derive(Event)]
/// Example event.
pub struct ExampleEvent {
    /// Unique identifier.
    pub id: u64,
}

/// Broadcast to the owning organization's private channel (SPEC-020).
/// Payload carries only data every org member may see.
#[derive(Event)]
#[event(broadcast(private = "organizations.{organization_id}"))]
pub struct ProjectCreated {
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// Project id.
    pub project_id: i64,
    /// Display name.
    pub name: String,
}

#[derive(Event)]
#[event(broadcast(private = "organizations.{organization_id}"))]
/// Member joined.
pub struct MemberJoined {
    /// Organization (tenant) this record belongs to.
    pub organization_id: i64,
    /// User this record belongs to.
    pub user_id: i64,
}
