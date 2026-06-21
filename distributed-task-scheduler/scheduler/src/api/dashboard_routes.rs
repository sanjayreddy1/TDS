use actix_web::{web, HttpResponse};

const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Task Scheduler Dashboard</title>
<style>
  * { margin: 0; padding: 0; box-sizing: border-box; }
  body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; background: #0f172a; color: #e2e8f0; padding: 20px; }
  h1 { font-size: 1.5rem; margin-bottom: 20px; color: #38bdf8; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 16px; margin-bottom: 24px; }
  .card { background: #1e293b; border-radius: 8px; padding: 16px; border: 1px solid #334155; }
  .card h3 { font-size: 0.75rem; text-transform: uppercase; color: #94a3b8; margin-bottom: 8px; }
  .card .value { font-size: 2rem; font-weight: 700; }
  .card .value.green { color: #22c55e; }
  .card .value.yellow { color: #eab308; }
  .card .value.red { color: #ef4444; }
  .card .value.blue { color: #38bdf8; }
  table { width: 100%; border-collapse: collapse; background: #1e293b; border-radius: 8px; overflow: hidden; }
  th, td { padding: 12px 16px; text-align: left; border-bottom: 1px solid #334155; }
  th { background: #334155; color: #94a3b8; font-size: 0.75rem; text-transform: uppercase; }
  .status { display: inline-block; padding: 2px 8px; border-radius: 4px; font-size: 0.75rem; font-weight: 600; }
  .status.completed { background: #22c55e20; color: #22c55e; }
  .status.running { background: #38bdf820; color: #38bdf8; }
  .status.failed { background: #ef444420; color: #ef4444; }
  .status.queued { background: #eab30820; color: #eab308; }
  .status.pending { background: #94a3b820; color: #94a3b8; }
  .status.cancelled { background: #6b728020; color: #6b7280; }
  #last-updated { text-align: right; color: #64748b; font-size: 0.8rem; margin-top: 8px; }
</style>
</head>
<body>
<h1>Task Scheduler Dashboard</h1>
<div class="grid" id="metrics"></div>
<h2 style="margin-bottom:12px;">Recent Jobs</h2>
<table><thead><tr><th>ID</th><th>Type</th><th>Priority</th><th>Status</th><th>Worker</th><th>Created</th></tr></thead><tbody id="jobs"></tbody></table>
<div id="last-updated"></div>
<script>
async function refresh() {
  try {
    const [metricsRes, jobsRes] = await Promise.all([
      fetch('/api/v1/metrics'),
      fetch('/api/v1/jobs')
    ]);
    const metrics = await metricsRes.json();
    const jobs = await jobsRes.json();

    document.getElementById('metrics').innerHTML = `
      <div class="card"><h3>Workers Online</h3><div class="value green">${metrics.workers_online}</div></div>
      <div class="card"><h3>Total Workers</h3><div class="value blue">${metrics.workers_total}</div></div>
      <div class="card"><h3>Queue Size</h3><div class="value yellow">${metrics.queue_size}</div></div>
      <div class="card"><h3>Running</h3><div class="value blue">${metrics.jobs_running}</div></div>
      <div class="card"><h3>Completed</h3><div class="value green">${metrics.jobs_completed}</div></div>
      <div class="card"><h3>Failed</h3><div class="value red">${metrics.jobs_failed}</div></div>
    `;

    document.getElementById('jobs').innerHTML = (jobs.jobs || []).slice(0, 20).map(j => `
      <tr>
        <td style="font-family:monospace;font-size:0.8rem;">${j.id.slice(0,8)}</td>
        <td>${j.job_type}</td>
        <td>${j.priority}</td>
        <td><span class="status ${j.status}">${j.status}</span></td>
        <td>${j.assigned_worker ? j.assigned_worker.slice(0,8) : '-'}</td>
        <td>${new Date(j.created_at).toLocaleString()}</td>
      </tr>
    `).join('');

    document.getElementById('last-updated').textContent = 'Last updated: ' + new Date().toLocaleTimeString();
  } catch(e) {
    document.getElementById('last-updated').textContent = 'Error: ' + e.message;
  }
}
refresh();
setInterval(refresh, 3000);
</script>
</body>
</html>"#;

pub async fn dashboard() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(DASHBOARD_HTML)
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/dashboard", web::get().to(dashboard));
}
