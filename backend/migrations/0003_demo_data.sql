-- Demo seed data for rust-crm
INSERT INTO
    users (name, email, password_hash, role, created_at)
VALUES
    (
        'Marcus Vance',
        'marcus.vance@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHZhbmNl$demo_hash_member_02',
        'member',
        NOW () - INTERVAL '75 days'
    ),
    (
        'Elena Rostova',
        'elena.rostova@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHJvc3RvdmE$demo_hash_member_03',
        'member',
        NOW () - INTERVAL '60 days'
    ),
    (
        'Devon Brooks',
        'devon.brooks@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdGJyb29rcw$demo_hash_member_04',
        'member',
        NOW () - INTERVAL '45 days'
    ),
    (
        'Priya Nair',
        'priya.nair@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdG5haXI$demo_hash_member_05',
        'member',
        NOW () - INTERVAL '30 days'
    );

INSERT INTO
    leads (
        name,
        company,
        email,
        phone,
        source,
        stage,
        status,
        created_at
    )
VALUES
    (
        'Liam Carter',
        'Northstar Logistics',
        'liam.carter@northstar.example',
        '+1-415-555-0101',
        'Website',
        'New',
        'Active',
        NOW () - INTERVAL '28 days'
    ),
    (
        'Sophia Chen',
        'Vertex Robotics',
        'sophia.chen@vertexrobotics.example',
        '+1-415-555-0102',
        'Referral',
        'Qualified',
        'Active',
        NOW () - INTERVAL '25 days'
    ),
    (
        'Noah Patel',
        'FinPulse Systems',
        'noah.patel@finpulse.example',
        '+1-212-555-0103',
        'Email',
        'Contacted',
        'Active',
        NOW () - INTERVAL '22 days'
    ),
    (
        'Maya Lin',
        'BrightLeaf Media',
        'maya.lin@brightleaf.example',
        '+1-312-555-0104',
        'Social Media',
        'New',
        'Active',
        NOW () - INTERVAL '20 days'
    ),
    (
        'Ethan Brooks',
        'Ironclad Security',
        'ethan.brooks@ironclad.example',
        '+1-646-555-0105',
        'Cold Call',
        'Contacted',
        'Active',
        NOW () - INTERVAL '18 days'
    ),
    (
        'Olivia Grant',
        'Harborview Health',
        'olivia.grant@harborview.example',
        '+1-617-555-0106',
        'Website',
        'Qualified',
        'Active',
        NOW () - INTERVAL '15 days'
    ),
    (
        'Lucas Meyer',
        'Alpen Cloud GmbH',
        'lucas.meyer@alpencloud.example',
        '+49-30-555-0107',
        'Referral',
        'Qualified',
        'Active',
        NOW () - INTERVAL '14 days'
    ),
    (
        'Ava Morales',
        'Solstice Energy',
        'ava.morales@solstice.example',
        '+1-512-555-0108',
        'Email',
        'Unqualified',
        'Inactive',
        NOW () - INTERVAL '12 days'
    ),
    (
        'James Wilson',
        'Crestline Retail',
        'james.wilson@crestline.example',
        '+1-206-555-0109',
        'Cold Call',
        'New',
        'Active',
        NOW () - INTERVAL '10 days'
    ),
    (
        'Zoe Nakamura',
        'Kintsugi Design',
        'zoe.nakamura@kintsugi.example',
        '+1-415-555-0110',
        'Social Media',
        'Contacted',
        'Active',
        NOW () - INTERVAL '8 days'
    ),
    (
        'Benjamin Ortiz',
        'Atlas Freight',
        'benjamin.ortiz@atlasfreight.example',
        '+1-305-555-0111',
        'Other',
        'Unqualified',
        'Inactive',
        NOW () - INTERVAL '6 days'
    ),
    (
        'Chloe Dubois',
        'Lumiere Labs',
        'chloe.dubois@lumierelabs.example',
        '+33-1-555-0112',
        'Website',
        'New',
        'Active',
        NOW () - INTERVAL '4 days'
    ),
    (
        'Daniel Kim',
        'Cobalt Analytics',
        'daniel.kim@cobalt.example',
        '+1-408-555-0113',
        'Referral',
        'Contacted',
        'Active',
        NOW () - INTERVAL '2 days'
    ),
    (
        'Hannah Abbott',
        'Redwood Bio',
        'hannah.abbott@redwoodbio.example',
        '+1-650-555-0114',
        'Other',
        'Qualified',
        'Active',
        NOW () - INTERVAL '1 day'
    );

INSERT INTO
    customers (name, company, email, phone, notes, created_at)
VALUES
    (
        'Rachel Green',
        'Acme Cloud Corp',
        'rachel.green@acmecloud.example',
        '+1-415-555-0201',
        'Enterprise tier customer; annual billing cycle in Q1.',
        NOW () - INTERVAL '80 days'
    ),
    (
        'Victor Stone',
        'Titan Manufacturing',
        'victor.stone@titanmfg.example',
        '+1-313-555-0202',
        'Requires quarterly security compliance reviews.',
        NOW () - INTERVAL '70 days'
    ),
    (
        'Nadia Koury',
        'Meridian FinTech',
        'nadia.koury@meridian.example',
        '+1-212-555-0203',
        'Multi-region deployment across US-East and EU-West.',
        NOW () - INTERVAL '65 days'
    ),
    (
        'Owen Gallagher',
        'Emerald BioTech',
        'owen.gallagher@emeraldbio.example',
        '+1-617-555-0204',
        'Key stakeholder for R&D team expansion.',
        NOW () - INTERVAL '55 days'
    ),
    (
        'Clara Jensen',
        'Nordic Shipping Co',
        'clara.jensen@nordicship.example',
        '+45-33-555-0205',
        'Prefers email updates over phone calls.',
        NOW () - INTERVAL '48 days'
    ),
    (
        'Tariq Al-Mansoor',
        'Oasis Ventures',
        'tariq@oasisventures.example',
        '+971-4-555-0206',
        'Interested in custom reporting exports.',
        NOW () - INTERVAL '40 days'
    ),
    (
        'Grace Hopper',
        'DeepSea Telemetry',
        'grace.hopper@deepsea.example',
        '+1-206-555-0207',
        'High-volume API usage; dedicated support contact.',
        NOW () - INTERVAL '32 days'
    ),
    (
        'Julian Vance',
        'Silverline Media',
        'julian.vance@silverline.example',
        '+1-310-555-0208',
        'Upgraded from starter plan last month.',
        NOW () - INTERVAL '24 days'
    ),
    (
        'Meera Krishnan',
        'Saffron Commerce',
        'meera.k@saffroncommerce.example',
        '+91-80-555-0209',
        'Expanding regional sales team in APAC.',
        NOW () - INTERVAL '16 days'
    ),
    (
        'Samir Haddad',
        'Cedar Hospitality',
        'samir.haddad@cedarhotels.example',
        '+1-702-555-0210',
        'Seasonal contract; renewal discussion in 60 days.',
        NOW () - INTERVAL '9 days'
    );

INSERT INTO
    deals (
        name,
        customer_id,
        amount,
        stage,
        expected_close,
        created_at
    )
VALUES
    (
        'Acme Cloud Annual Renewal',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'rachel.green@acmecloud.example'
        ),
        48000.00,
        'Won',
        CURRENT_DATE - 15,
        NOW () - INTERVAL '60 days'
    ),
    (
        'Acme Seat Expansion (50 Users)',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'rachel.green@acmecloud.example'
        ),
        18500.00,
        'Negotiation',
        CURRENT_DATE + 14,
        NOW () - INTERVAL '20 days'
    ),
    (
        'Titan ERP Integration',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'victor.stone@titanmfg.example'
        ),
        75000.00,
        'Proposal',
        CURRENT_DATE + 30,
        NOW () - INTERVAL '35 days'
    ),
    (
        'Titan Compliance Add-on',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'victor.stone@titanmfg.example'
        ),
        12000.00,
        'Qualified',
        CURRENT_DATE + 45,
        NOW () - INTERVAL '18 days'
    ),
    (
        'Meridian Core Platform License',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'nadia.koury@meridian.example'
        ),
        120000.00,
        'Won',
        CURRENT_DATE - 30,
        NOW () - INTERVAL '62 days'
    ),
    (
        'Meridian EU Region Rollout',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'nadia.koury@meridian.example'
        ),
        54000.00,
        'Negotiation',
        CURRENT_DATE + 10,
        NOW () - INTERVAL '25 days'
    ),
    (
        'Emerald Lab Data Pipeline',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'owen.gallagher@emeraldbio.example'
        ),
        34000.00,
        'Proposal',
        CURRENT_DATE + 21,
        NOW () - INTERVAL '28 days'
    ),
    (
        'Nordic Fleet Tracking Suite',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'clara.jensen@nordicship.example'
        ),
        62500.00,
        'Qualified',
        CURRENT_DATE + 40,
        NOW () - INTERVAL '22 days'
    ),
    (
        'Oasis Portfolio Dashboard',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'tariq@oasisventures.example'
        ),
        29000.00,
        'New',
        CURRENT_DATE + 60,
        NOW () - INTERVAL '12 days'
    ),
    (
        'DeepSea Telemetry Enterprise',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'grace.hopper@deepsea.example'
        ),
        95000.00,
        'Won',
        CURRENT_DATE - 5,
        NOW () - INTERVAL '30 days'
    ),
    (
        'Silverline AdTech Sync',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'julian.vance@silverline.example'
        ),
        15500.00,
        'Lost',
        CURRENT_DATE - 7,
        NOW () - INTERVAL '21 days'
    ),
    (
        'Saffron Checkout Optimization',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'meera.k@saffroncommerce.example'
        ),
        41000.00,
        'Proposal',
        CURRENT_DATE + 18,
        NOW () - INTERVAL '14 days'
    ),
    (
        'Cedar Multi-Property POS',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'samir.haddad@cedarhotels.example'
        ),
        27500.00,
        'New',
        CURRENT_DATE + 50,
        NOW () - INTERVAL '8 days'
    ),
    (
        'Cedar Loyalty Module',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'samir.haddad@cedarhotels.example'
        ),
        9800.00,
        'Lost',
        CURRENT_DATE - 2,
        NOW () - INTERVAL '15 days'
    ),
    (
        'Saffron APAC Analytics Pack',
        (
            SELECT
                id
            FROM
                customers
            WHERE
                email = 'meera.k@saffroncommerce.example'
        ),
        22000.00,
        'Qualified',
        CURRENT_DATE + 35,
        NOW () - INTERVAL '5 days'
    );

INSERT INTO
    activities (
        title,
        related_to,
        activity_type,
        due_at,
        status,
        created_by,
        created_at
    )
VALUES
    (
        'Kickoff call with Acme Cloud',
        'Acme Cloud Corp',
        'Call',
        NOW () - INTERVAL '10 days',
        'Completed',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'alice.morgan@crm-demo.io'
        ),
        NOW () - INTERVAL '14 days'
    ),
    (
        'Send Titan ERP security questionnaire',
        'Titan Manufacturing',
        'Email',
        NOW () - INTERVAL '3 days',
        'Completed',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'marcus.vance@crm-demo.io'
        ),
        NOW () - INTERVAL '7 days'
    ),
    (
        'Contract redline review with Meridian',
        'Meridian FinTech',
        'Meeting',
        NOW () + INTERVAL '2 days',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'elena.rostova@crm-demo.io'
        ),
        NOW () - INTERVAL '5 days'
    ),
    (
        'Prepare custom pricing sheet for Emerald',
        'Emerald BioTech',
        'Task',
        NOW () + INTERVAL '1 day',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'devon.brooks@crm-demo.io'
        ),
        NOW () - INTERVAL '4 days'
    ),
    (
        'Discovery call with Sophia Chen',
        'Vertex Robotics',
        'Call',
        NOW () - INTERVAL '1 day',
        'Completed',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'priya.nair@crm-demo.io'
        ),
        NOW () - INTERVAL '6 days'
    ),
    (
        'Follow-up email on Nordic Fleet proposal',
        'Nordic Shipping Co',
        'Email',
        NOW () + INTERVAL '3 days',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'marcus.vance@crm-demo.io'
        ),
        NOW () - INTERVAL '3 days'
    ),
    (
        'Quarterly business review with DeepSea',
        'DeepSea Telemetry',
        'Meeting',
        NOW () + INTERVAL '7 days',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'alice.morgan@crm-demo.io'
        ),
        NOW () - INTERVAL '2 days'
    ),
    (
        'Verify Saffron APAC API sandbox access',
        'Saffron Commerce',
        'Task',
        NOW () + INTERVAL '4 days',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'devon.brooks@crm-demo.io'
        ),
        NOW () - INTERVAL '2 days'
    ),
    (
        'Cold outreach to Northstar Logistics',
        'Northstar Logistics',
        'Call',
        NOW () + INTERVAL '1 day',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'priya.nair@crm-demo.io'
        ),
        NOW () - INTERVAL '1 day'
    ),
    (
        'Send onboarding guide to Cedar Hospitality',
        'Cedar Hospitality',
        'Email',
        NOW () - INTERVAL '4 days',
        'Completed',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'elena.rostova@crm-demo.io'
        ),
        NOW () - INTERVAL '8 days'
    ),
    (
        'Demo walkthrough for Oasis Ventures',
        'Oasis Ventures',
        'Meeting',
        NOW () + INTERVAL '5 days',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'marcus.vance@crm-demo.io'
        ),
        NOW () - INTERVAL '1 day'
    ),
    (
        'Archive lost deal notes for Silverline',
        'Silverline Media',
        'Task',
        NOW () - INTERVAL '2 days',
        'Completed',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'devon.brooks@crm-demo.io'
        ),
        NOW () - INTERVAL '6 days'
    ),
    (
        'Technical scoping call with Redwood Bio',
        'Redwood Bio',
        'Call',
        NOW () + INTERVAL '6 days',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'elena.rostova@crm-demo.io'
        ),
        NOW () - INTERVAL '1 day'
    ),
    (
        'Send case studies to Harborview Health',
        'Harborview Health',
        'Email',
        NOW () + INTERVAL '2 days',
        'Pending',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'priya.nair@crm-demo.io'
        ),
        NOW () - INTERVAL '2 days'
    );

INSERT INTO
    reports (
        title,
        date_from,
        date_to,
        format,
        created_by,
        created_at
    )
VALUES
    (
        'Q3 Pipeline Summary',
        DATE '2026-07-01',
        DATE '2026-09-30',
        'PDF',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'alice.morgan@crm-demo.io'
        ),
        NOW () - INTERVAL '45 days'
    ),
    (
        'Q3 Closed-Won Revenue Export',
        DATE '2026-07-01',
        DATE '2026-09-30',
        'CSV',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'alice.morgan@crm-demo.io'
        ),
        NOW () - INTERVAL '44 days'
    ),
    (
        'Monthly Lead Conversion Report',
        CURRENT_DATE - 30,
        CURRENT_DATE,
        'PDF',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'marcus.vance@crm-demo.io'
        ),
        NOW () - INTERVAL '10 days'
    ),
    (
        'Enterprise Customer Activity Log',
        CURRENT_DATE - 60,
        CURRENT_DATE,
        'CSV',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'elena.rostova@crm-demo.io'
        ),
        NOW () - INTERVAL '7 days'
    ),
    (
        'Weekly Sales Forecast',
        CURRENT_DATE - 7,
        CURRENT_DATE,
        'PDF',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'devon.brooks@crm-demo.io'
        ),
        NOW () - INTERVAL '3 days'
    ),
    (
        'Outbound Lead Source Breakdown',
        CURRENT_DATE - 90,
        CURRENT_DATE,
        'CSV',
        (
            SELECT
                id
            FROM
                users
            WHERE
                email = 'priya.nair@crm-demo.io'
        ),
        NOW () - INTERVAL '1 day'
    );