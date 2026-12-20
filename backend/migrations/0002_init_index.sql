CREATE INDEX idx_leads_created_at ON leads (created_at);

CREATE INDEX idx_deals_stage ON deals (stage);

CREATE INDEX idx_customers_deals ON customers (id);

CREATE INDEX idx_activities_due_at ON activities (due_at);