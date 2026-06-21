# Sequence Diagrams

## Job Submission and Execution

```
Client          Scheduler         Queue         Worker         Database
  │                 │               │             │               │
  │  POST /jobs     │               │             │               │
  ├────────────────►│               │             │               │
  │                 │  Enqueue Job  │             │               │
  │                 ├──────────────►│             │               │
  │                 │               │             │               │
  │  201 Created    │               │             │               │
  │◄────────────────┤               │             │               │
  │                 │               │             │               │
  │                 │  Dequeue Job  │             │               │
  │                 │◄──────────────┤             │               │
  │                 │               │             │               │
  │                 │  Assign Job   │             │               │
  │                 ├────────────────────────────►│               │
  │                 │               │             │               │
  │                 │               │   Execute   │               │
  │                 │               │◄───────────►│               │
  │                 │               │             │               │
  │                 │  Submit Result│             │               │
  │                 │◄────────────────────────────┤               │
  │                 │               │             │               │
  │                 │  Update Job   │             │               │
  │                 ├───────────────────────────────►            │
  │                 │               │             │               │
```

## Heartbeat Monitoring

```
Worker                    Scheduler
  │                          │
  │  POST /heartbeat         │
  ├─────────────────────────►│
  │      200 OK              │
  │◄─────────────────────────┤
  │                          │
  │  (Heartbeat interval)    │
  │                          │
  │  POST /heartbeat         │
  ├─────────────────────────►│
  │      200 OK              │
  │◄─────────────────────────┤
  │                          │
  │     ...times out...      │
  │                          │
  │  Worker marked offline   │
  │  Jobs reassigned         │
```

## Retry Flow

```
Worker          Scheduler        Queue
  │                 │              │
  │  Job Failed     │              │
  ├────────────────►│              │
  │                 │              │
  │                 │  Retry?      │
  │                 │  (count <    │
  │                 │   max?)      │
  │                 │    │         │
  │                 │◄───┘         │
  │                 │              │
  │          Yes    │  Re-enqueue  │
  │                 ├─────────────►│
  │                 │  (after      │
  │                 │   delay)     │
  │                 │              │
  │          No     │              │
  │                 │  Dead Letter │
  │                 │  Queue       │
```

## Worker Registration

```
Worker                    Scheduler              Database
  │                          │                      │
  │  POST /workers           │                      │
  ├─────────────────────────►│                      │
  │                          │  INSERT worker        │
  │                          ├─────────────────────►│
  │                          │                      │
  │  201 Created (worker_id) │                      │
  │◄─────────────────────────┤                      │
  │                          │                      │
  │  Start heartbeat loop    │                      │
  │◄───────────┐             │                      │
```
