# Rust CRM

## A full-stack CRM application built with **Rust** — an **Axum + SQLx + PostgreSQL** backend and a **Dioxus 0.7 (WebAssembly)** frontend — packaged with multi-stage Dockerfiles and Docker Compose for one-command deployment.

## Features

- **Dashboard**: Won revenue, active pipeline value, win rate, month-over-month new leads, interactive 6-month sales chart (Revenue/Deals toggle, Bars/Trend view, average reference line, hover tooltips), interactive pipeline donut chart, upcoming follow-ups with one-click completion, and latest activities.
- **Leads**: Search, stage/status filtering, detail view, full CRUD, and one-click conversion to customer.
- **Customers**: Account directory, detail view with linked deals, quick deal creation, and full CRUD.
- **Sales Pipeline (Deals)**: Board (Kanban drag-and-drop with optimistic updates) and List views, colored stage pills, stage-picker modal for New/Edit, and full CRUD.
- **Activities**: Call/Meeting/Email/Task tracking with due dates, notes, overdue highlighting, filtering, one-click completion, and full CRUD.
- **Reports**: Saved date-range snapshots with KPI summaries (leads, customers, won/lost deals, win rate, revenue, average deal) and authenticated CSV exports.
- **Team & Auth**: JWT authentication with Argon2 password hashing, profile and password settings, and admin-only user creation/deletion.
- **Live System Status**: Built-in `/api/health` database connectivity check in Settings.

---

## Tech Stack

| Layer          | Technologies                                                                                                                                    |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| **Backend**    | Rust (Edition 2024), Axum 0.8, SQLx 0.9 (`tls-rustls-ring-webpki`), PostgreSQL 16, Tokio, Argon2, JWT (`jsonwebtoken`), `tower-http`, `tracing` |
| **Frontend**   | Rust (Edition 2024), Dioxus 0.7 (WASM + Router), `gloo-net`, `gloo-storage`, `gloo-timers`, Chrono, Serde                                       |
| **Deployment** | Multi-stage Dockerfiles (`cargo-chef`, `debian:bookworm-slim`, `nginx:1.27-alpine`), Docker Compose                                             |

---

## Project Structure

```text
rust-crm/
├── backend/
│   ├── migrations/          # SQLx migrations (schema, indexes, demo seed data)
│   ├── src/
│   │   ├── handlers/        # HTTP route handlers
│   │   ├── models/          # Request/response DTOs & SQL projections
│   │   ├── service/         # Auth helpers & initial admin bootstrap
│   │   ├── config.rs
│   │   ├── error.rs
│   │   ├── main.rs
│   │   ├── routes.rs
│   │   └── state.rs
│   ├── docker-compose.yml   # Local Postgres-only compose file
│   ├── Dockerfile           # Multi-stage backend image
│   └── Cargo.toml
├── frontend/
│   ├── assets/main.css      # Design system & responsive styles
│   ├── nginx/               # Runtime BACKEND_URL proxy template & entrypoint script
│   ├── src/
│   │   ├── components/      # Shell, modals, toasts, pills, inline SVG icons
│   │   ├── pages/           # Login, Dashboard, Leads, Customers, Deals, Activities, Reports, Users, Settings
│   │   ├── api.rs           # Authenticated fetch client & CSV download helper
│   │   ├── main.rs          # Routes & app root
│   │   └── models.rs        # DTOs, constants, INR & date formatters
│   ├── Dioxus.toml          # Dev proxy (/api -> http://localhost:3000/api/)
│   ├── Dockerfile           # Multi-stage Dioxus WASM + Nginx image
│   └── Cargo.toml
├── .env.example             # Environment variable template for Docker Compose
└── docker-compose.yml       # Full stack: db + backend + frontend
```

---

## Quick Start (Docker Compose)

1. Copy the environment template and set your own passwords/secrets:

   ```sh
   cp .env.example .env
   ```

2. Build and start PostgreSQL, the backend API, and the Nginx-served frontend:

   ```sh
   docker compose up --build
   ```

   _(If you already have a `backend/.env`, you can reuse it directly with `docker compose --env-file backend/.env up --build`.)_

3. Open the app:
   - **Frontend**: `http://localhost:8080`
   - **Backend health**: `http://localhost:3000/api/health`
   - **PostgreSQL**: `localhost:5436`

4. Sign in with the `ADMIN_EMAIL` and `ADMIN_PASSWORD` configured in your `.env`. The backend automatically runs migrations and bootstraps the first admin user on startup.

> **Resetting demo data**: If you modify a migration or want a clean seeded database, reset the volume with:
>
> ```sh
> docker compose down -v
> docker compose up --build
> ```

---

## Standalone Frontend Container

The frontend container uses Nginx to serve the compiled WASM bundle and reverse-proxy `/api/` to `BACKEND_URL` at **runtime** (no image rebuild required when switching backends, and no cross-origin CORS issues):

```sh
docker build -t crm-frontend ./frontend

# Internal Docker network service
docker run -d -p 8080:80 -e BACKEND_URL=http://backend:3000 crm-frontend

# External HTTPS backend
docker run -d -p 8080:80 -e BACKEND_URL=https://api.example.com crm-frontend
```

---

## Local Development

### Prerequisites

- Rust toolchain (`rustup target add wasm32-unknown-unknown`)
- Dioxus CLI (`dx`) matching `0.7.x`
- Docker (for PostgreSQL)

### Run Services

```sh
# 1. Start PostgreSQL
docker compose -f backend/docker-compose.yml --env-file backend/.env up -d

# 2. Run backend API (http://localhost:3000)
cd backend && cargo run

# 3. Run frontend dev server (proxies /api/ to http://localhost:3000/api/)
cd frontend && dx serve --platform web
```

_(Alternatively, build the frontend into static files and set `STATIC_DIR` on the backend to serve both from a single process.)_

---

## Environment Variables

| Variable            | Required           | Default               | Description                                                                  |
| ------------------- | ------------------ | --------------------- | ---------------------------------------------------------------------------- |
| `POSTGRES_USER`     | No                 | `crm`                 | PostgreSQL username                                                          |
| `POSTGRES_PASSWORD` | **Yes**            | —                     | PostgreSQL password (avoid unescaped URL-special characters in Compose)      |
| `POSTGRES_DB`       | No                 | `crm`                 | PostgreSQL database name                                                     |
| `POSTGRES_PORT`     | No                 | `5436`                | Host port mapped to PostgreSQL `5432`                                        |
| `DATABASE_URL`      | Standalone backend | —                     | Full PostgreSQL connection string (auto-built as `@db:5432` in root Compose) |
| `JWT_SECRET`        | **Yes**            | —                     | Secret key used to sign/verify JWT tokens                                    |
| `ADMIN_NAME`        | No                 | `Admin`               | Name of the initial admin account                                            |
| `ADMIN_EMAIL`       | **Yes**            | —                     | Email of the initial admin account                                           |
| `ADMIN_PASSWORD`    | **Yes**            | —                     | Password of the initial admin account                                        |
| `PORT`              | No                 | `3000`                | Backend listen port inside container/process                                 |
| `BACKEND_PORT`      | No                 | `3000`                | Host port mapped to backend                                                  |
| `FRONTEND_PORT`     | No                 | `8080`                | Host port mapped to frontend                                                 |
| `BACKEND_URL`       | No                 | `http://backend:3000` | Upstream API URL proxied by Nginx for `/api/`                                |
| `STATIC_DIR`        | No                 | unset                 | Optional directory for serving SPA assets directly from Axum                 |
| `RUST_LOG`          | No                 | `info`                | Tracing log filter                                                           |

---

## API Endpoints

All endpoints are mounted under `/api`:

| Group          | Endpoints                                                                                                                                         |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Health**     | `GET /health`                                                                                                                                     |
| **Auth**       | `POST /auth/login`, `GET /auth/me`, `PUT /auth/me`, `PUT /auth/password`                                                                          |
| **Users**      | `GET /users`, `POST /users` _(admin)_, `DELETE /users/{id}` _(admin)_                                                                             |
| **Dashboard**  | `GET /dashboard`                                                                                                                                  |
| **Leads**      | `GET /leads`, `POST /leads`, `GET /leads/{id}`, `PUT /leads/{id}`, `DELETE /leads/{id}`, `PUT /leads/{id}/convert`                                |
| **Customers**  | `GET /customers`, `POST /customers`, `GET /customers/{id}`, `PUT /customers/{id}`, `DELETE /customers/{id}`                                       |
| **Deals**      | `GET /deals`, `POST /deals`, `GET /deals/{id}`, `PUT /deals/{id}`, `DELETE /deals/{id}`                                                           |
| **Activities** | `GET /activities`, `POST /activities`, `GET /activities/{id}`, `PUT /activities/{id}`, `DELETE /activities/{id}`, `PUT /activities/{id}/complete` |
| **Reports**    | `GET /reports`, `POST /reports`, `GET /reports/{id}`, `GET /reports/{id}/csv`                                                                     |

---

## Demo Seed Data

A fresh database is automatically seeded by `backend/migrations/0003_demo_data.sql` with:

- **8 team members**
- **50 leads** (22 current month, 15 last month, 13 earlier across all 6 sources & 4 stages)
- **30 customers** across Indian & global industries
- **80 deals** in INR (`₹2.8L`–`₹48.5L`): 32 Won across the last 6 months (`₹6.63Cr` total), 10 Lost (~76% win rate), 38 active pipeline deals
- **45 activities** (3 overdue pending, 16 upcoming pending, 26 completed)
- **10 saved reports** covering monthly, quarterly, and 6-month windows
