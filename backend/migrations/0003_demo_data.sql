-- Demo seed data for rust-crm (INR scale, rich multi-month variety for dashboard & reports)
-- Note: runs before 0004_drop_report_format.sql (reports.format still exists)
-- and before 0005_add_activity_notes.sql (activities.notes does not exist yet).

INSERT INTO
    users (name, email, password_hash, role, created_at)
VALUES
    (
        'Ananya Sharma',
        'ananya.sharma@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNoYXJtYQ$demo_hash_member_01',
        'member',
        NOW() - INTERVAL '180 days'
    ),
    (
        'Rohan Verma',
        'rohan.verma@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHZlcm1h$demo_hash_member_02',
        'member',
        NOW() - INTERVAL '160 days'
    ),
    (
        'Priya Nair',
        'priya.nair@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdG5haXI$demo_hash_member_03',
        'member',
        NOW() - INTERVAL '145 days'
    ),
    (
        'Vikram Malhotra',
        'vikram.malhotra@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdG1hbGhvdHJh$demo_hash_member_04',
        'member',
        NOW() - INTERVAL '120 days'
    ),
    (
        'Sneha Kulkarni',
        'sneha.kulkarni@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdGt1bGthcm5p$demo_hash_member_05',
        'member',
        NOW() - INTERVAL '95 days'
    ),
    (
        'Marcus Vance',
        'marcus.vance@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHZhbmNl$demo_hash_member_06',
        'member',
        NOW() - INTERVAL '75 days'
    ),
    (
        'Elena Rostova',
        'elena.rostova@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHJvc3RvdmE$demo_hash_member_07',
        'member',
        NOW() - INTERVAL '60 days'
    ),
    (
        'Arjun Menon',
        'arjun.menon@crm-demo.io',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FsdG1lbm9u$demo_hash_member_08',
        'member',
        NOW() - INTERVAL '40 days'
    );

-- =========================================================================
-- Leads: 50 total (22 this month, 15 last month, 13 earlier)
-- Covers all 6 sources, all 4 stages, Active & Inactive statuses
-- =========================================================================
INSERT INTO
    leads (name, company, email, phone, source, stage, status, created_at)
VALUES
    -- Current month (22 leads — guaranteed inside date_trunc('month', NOW()))
    ('Aarav Mehta', 'Zenith FinCorp', 'aarav.mehta@zenithfincorp.example', '+91-98201-11001', 'Website', 'New', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.04),
    ('Diya Banerjee', 'Kaveri Logistics', 'diya.banerjee@kaverilog.example', '+91-98301-11002', 'Referral', 'Qualified', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.08),
    ('Kabir Joshi', 'Indus Cloud Systems', 'kabir.joshi@induscloud.example', '+91-98450-11003', 'Email', 'Contacted', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.12),
    ('Isha Kapoor', 'Deccan HealthTech', 'isha.kapoor@deccanhealth.example', '+91-98111-11004', 'Social Media', 'New', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.16),
    ('Vivaan Reddy', 'Charminar Energy', 'vivaan.reddy@charminar.example', '+91-98490-11005', 'Cold Call', 'Contacted', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.21),
    ('Anvi Deshmukh', 'Sahyadri AgroTech', 'anvi.d@sahyadriagro.example', '+91-98220-11006', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.25),
    ('Siddharth Rao', 'PulsePay India', 'siddharth.rao@pulsepay.example', '+91-98800-11007', 'Referral', 'Qualified', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.30),
    ('Megha Bhat', 'Malabar Retail Hub', 'megha.bhat@malabarretail.example', '+91-98470-11008', 'Email', 'Unqualified', 'Inactive', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.34),
    ('Aditya Khanna', 'Vayu Robotics', 'aditya.khanna@vayurobotics.example', '+91-98100-11009', 'Cold Call', 'New', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.39),
    ('Neha Agarwal', 'Shakti Solar Pvt', 'neha.agarwal@shaktisolar.example', '+91-98290-11010', 'Social Media', 'Contacted', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.43),
    ('Karan Malhotra', 'Orbit Mobility', 'karan.m@orbitmobility.example', '+91-98180-11011', 'Other', 'Unqualified', 'Inactive', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.48),
    ('Pooja Iyer', 'Coromandel Pharma', 'pooja.iyer@coromandel.example', '+91-98400-11012', 'Website', 'New', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.52),
    ('Nikhil Tiwari', 'Narmada Infra Ltd', 'nikhil.tiwari@narmadainfra.example', '+91-98260-11013', 'Referral', 'Contacted', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.57),
    ('Riya Chatterjee', 'Banyan EdTech', 'riya.c@banyanedtech.example', '+91-98310-11014', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.61),
    ('Harsh Vardhan', 'Aravalli Textiles', 'harsh.v@aravallitextiles.example', '+91-98280-11015', 'Email', 'New', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.66),
    ('Tanvi Gokhale', 'Konkan Marine', 'tanvi.g@konkanmarine.example', '+91-98230-11016', 'Cold Call', 'Contacted', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.70),
    ('Liam Carter', 'Northstar Logistics', 'liam.carter@northstar.example', '+1-415-555-0101', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.75),
    ('Sophia Chen', 'Vertex Robotics', 'sophia.chen@vertexrobotics.example', '+1-415-555-0102', 'Referral', 'New', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.79),
    ('Devika Pillai', 'Nilgiri Foods', 'devika.pillai@nilgirifoods.example', '+91-98430-11019', 'Social Media', 'Contacted', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.84),
    ('Manish Saxena', 'Yamuna Security', 'manish.saxena@yamunasec.example', '+91-98115-11020', 'Other', 'New', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.88),
    ('Shruti Hegde', 'Coastal BioLabs', 'shruti.hegde@coastallabs.example', '+91-98860-11021', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.92),
    ('Gaurav Jain', 'Marwari Capital', 'gaurav.jain@marwaricap.example', '+91-98205-11022', 'Referral', 'Contacted', 'Active', date_trunc('month', NOW()) + (NOW() - date_trunc('month', NOW())) * 0.96),

    -- Last month (15 leads)
    ('Noah Patel', 'FinPulse Systems', 'noah.patel@finpulse.example', '+1-212-555-0103', 'Email', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '2 days'),
    ('Maya Lin', 'BrightLeaf Media', 'maya.lin@brightleaf.example', '+1-312-555-0104', 'Social Media', 'New', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '4 days'),
    ('Ethan Brooks', 'Ironclad Security', 'ethan.brooks@ironclad.example', '+1-646-555-0105', 'Cold Call', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '6 days'),
    ('Olivia Grant', 'Harborview Health', 'olivia.grant@harborview.example', '+1-617-555-0106', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '8 days'),
    ('Lucas Meyer', 'Alpen Cloud GmbH', 'lucas.meyer@alpencloud.example', '+49-30-555-0107', 'Referral', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '10 days'),
    ('Ava Morales', 'Solstice Energy', 'ava.morales@solstice.example', '+1-512-555-0108', 'Email', 'Unqualified', 'Inactive', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '12 days'),
    ('Pranav Kulkarni', 'Deccan Motors', 'pranav.k@deccanmotors.example', '+91-98225-11029', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '14 days'),
    ('Kavita Dubey', 'Vindhya Telecom', 'kavita.dubey@vindhyatel.example', '+91-98930-11030', 'Cold Call', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '16 days'),
    ('Sameer Qureshi', 'Nizam Interiors', 'sameer.q@nizaminteriors.example', '+91-98480-11031', 'Social Media', 'Unqualified', 'Inactive', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '18 days'),
    ('Bhavna Singh', 'Ganga Textiles', 'bhavna.singh@gangatex.example', '+91-98390-11032', 'Referral', 'New', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '19 days'),
    ('Tarun Arora', 'Sutlej Logistics', 'tarun.arora@sutlejlog.example', '+91-98140-11033', 'Email', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '21 days'),
    ('James Wilson', 'Crestline Retail', 'james.wilson@crestline.example', '+1-206-555-0109', 'Cold Call', 'New', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '22 days'),
    ('Zoe Nakamura', 'Kintsugi Design', 'zoe.nakamura@kintsugi.example', '+1-415-555-0110', 'Social Media', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '24 days'),
    ('Deepak Shetty', 'Karavali Resorts', 'deepak.shetty@karavali.example', '+91-98455-11036', 'Other', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '25 days'),
    ('Swati Mishra', 'Odisha Steelworks', 'swati.mishra@odishasteel.example', '+91-98610-11037', 'Website', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '27 days'),

    -- 2 to 5 months ago (13 leads)
    ('Benjamin Ortiz', 'Atlas Freight', 'benjamin.ortiz@atlasfreight.example', '+1-305-555-0111', 'Other', 'Unqualified', 'Inactive', date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '4 days'),
    ('Chloe Dubois', 'Lumiere Labs', 'chloe.dubois@lumierelabs.example', '+33-1-555-0112', 'Website', 'New', 'Active', date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '9 days'),
    ('Daniel Kim', 'Cobalt Analytics', 'daniel.kim@cobalt.example', '+1-408-555-0113', 'Referral', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '14 days'),
    ('Hannah Abbott', 'Redwood Bio', 'hannah.abbott@redwoodbio.example', '+1-650-555-0114', 'Other', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '19 days'),
    ('Rajeshwar Nair', 'Travancore AI', 'raj.nair@travancoreai.example', '+91-98475-11042', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '23 days'),
    ('Pallavi Joshi', 'Peshwa Plastics', 'pallavi.j@peshwaplastics.example', '+91-98235-11043', 'Cold Call', 'Unqualified', 'Inactive', date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '5 days'),
    ('Varun Sethi', 'Himalaya ColdChain', 'varun.sethi@himalayacold.example', '+91-98160-11044', 'Referral', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '12 days'),
    ('Simran Kaur', 'Doaba Agro Foods', 'simran.kaur@doabaagro.example', '+91-98150-11045', 'Social Media', 'New', 'Active', date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '20 days'),
    ('Alok Tiwari', 'Kashi Solar Grids', 'alok.tiwari@kashisolar.example', '+91-98380-11046', 'Email', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '6 days'),
    ('Farah Siddiqui', 'Aurelia Jewels', 'farah.s@aureliajewels.example', '+91-98208-11047', 'Social Media', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '15 days'),
    ('Kunal Bhasin', 'Trikuta Hospitality', 'kunal.bhasin@trikuta.example', '+91-98105-11048', 'Cold Call', 'Unqualified', 'Inactive', date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '24 days'),
    ('Nandini Bose', 'Hooghly Marine', 'nandini.bose@hooghlymarine.example', '+91-98305-11049', 'Website', 'Qualified', 'Active', date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '8 days'),
    ('Yashwant Patil', 'Vidarbha Seeds', 'yashwant.p@vidarbhaseeds.example', '+91-98238-11050', 'Other', 'Contacted', 'Active', date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '18 days');

-- =========================================================================
-- Customers: 30 diverse Indian & global enterprise accounts
-- =========================================================================
INSERT INTO
    customers (name, company, email, phone, notes, created_at)
VALUES
    ('Meera Krishnan', 'Saffron Commerce', 'meera.k@saffroncommerce.example', '+91-80-5550-0201', 'Pan-India omnichannel retailer; annual contract renews in Q4.', NOW() - INTERVAL '170 days'),
    ('Rakesh Gupta', 'BharatPay Technologies', 'rakesh.gupta@bharatpay.example', '+91-22-5550-0202', 'High-volume UPI and card gateway client; strict SLA tier.', NOW() - INTERVAL '165 days'),
    ('Sunita Reddy', 'Apollo Diagnostics Labs', 'sunita.reddy@apollodiag.example', '+91-40-5550-0203', 'Multi-city lab network deploying CRM across 140 clinics.', NOW() - INTERVAL '158 days'),
    ('Amitabh Sen', 'Hooghly Steel & Alloys', 'amitabh.sen@hooghlysteel.example', '+91-33-5550-0204', 'Industrial B2B account; prefers quarterly executive reviews.', NOW() - INTERVAL '152 days'),
    ('Rachel Green', 'Acme Cloud Corp', 'rachel.green@acmecloud.example', '+1-415-555-0205', 'Enterprise tier customer; annual billing cycle in Q1.', NOW() - INTERVAL '146 days'),
    ('Victor Stone', 'Titan Manufacturing', 'victor.stone@titanmfg.example', '+1-313-555-0206', 'Requires quarterly security compliance reviews.', NOW() - INTERVAL '140 days'),
    ('Nadia Koury', 'Meridian FinTech', 'nadia.koury@meridian.example', '+1-212-555-0207', 'Multi-region deployment across Mumbai, London, and New York.', NOW() - INTERVAL '134 days'),
    ('Prakash Iyer', 'Kaveri Infra Group', 'prakash.iyer@kaveriinfra.example', '+91-44-5550-0208', 'Infrastructure EPC firm tracking government & private tenders.', NOW() - INTERVAL '128 days'),
    ('Divya Menon', 'Malabar Exports Ltd', 'divya.menon@malabarexports.example', '+91-484-555-0209', 'International spice & commodity exporter across 24 countries.', NOW() - INTERVAL '122 days'),
    ('Sanjay Deshpande', 'Pune Auto Components', 'sanjay.d@puneauto.example', '+91-20-5550-0210', 'Tier-1 OEM supplier expanding dealer management portal.', NOW() - INTERVAL '116 days'),
    ('Owen Gallagher', 'Emerald BioTech', 'owen.gallagher@emeraldbio.example', '+1-617-555-0211', 'Key stakeholder for R&D team expansion.', NOW() - INTERVAL '110 days'),
    ('Clara Jensen', 'Nordic Shipping Co', 'clara.jensen@nordicship.example', '+45-33-555-0212', 'Prefers email updates over phone calls.', NOW() - INTERVAL '104 days'),
    ('Tariq Al-Mansoor', 'Oasis Ventures', 'tariq@oasisventures.example', '+971-4-555-0213', 'Interested in custom reporting exports for portfolio cos.', NOW() - INTERVAL '98 days'),
    ('Nitin Bansal', 'Arjun Cloud Infra', 'nitin.bansal@arjuncloud.example', '+91-124-555-0214', 'Data-center provider scaling enterprise sales pod.', NOW() - INTERVAL '92 days'),
    ('Anjali Verma', 'Lakshmi Textiles', 'anjali.verma@lakshmitex.example', '+91-261-555-0215', 'Wholesale distribution across 800+ retail partners.', NOW() - INTERVAL '86 days'),
    ('Suresh Pillai', 'Veda Pharma Labs', 'suresh.pillai@vedapharma.example', '+91-79-5550-0216', 'Field rep tracking for 300+ medical representatives.', NOW() - INTERVAL '80 days'),
    ('Grace Hopper', 'DeepSea Telemetry', 'grace.hopper@deepsea.example', '+1-206-555-0217', 'High-volume API usage; dedicated support contact.', NOW() - INTERVAL '74 days'),
    ('Julian Vance', 'Silverline Media', 'julian.vance@silverline.example', '+1-310-555-0218', 'Digital ad agency evaluating annual platform upgrade.', NOW() - INTERVAL '68 days'),
    ('Samir Haddad', 'Cedar Hospitality', 'samir.haddad@cedarhotels.example', '+1-702-555-0219', 'Boutique hotel chain; seasonal contract renewal.', NOW() - INTERVAL '62 days'),
    ('Deepika Rao', 'Chola Wealth Advisors', 'deepika.rao@cholawealth.example', '+91-80-5550-0220', 'Private wealth advisory handling HNI client portfolios.', NOW() - INTERVAL '56 days'),
    ('Manoj Kumar', 'Gati Express Freight', 'manoj.kumar@gatiexpress.example', '+91-11-5550-0221', 'Cold-chain & express logistics covering 19,000 pin codes.', NOW() - INTERVAL '50 days'),
    ('Ritika Sharma', 'Swadeshi Foods Co', 'ritika.sharma@swadeshifoods.example', '+91-141-555-0222', 'FMCG brand expanding modern trade and D2C channels.', NOW() - INTERVAL '44 days'),
    ('Ashok Narayanan', 'Kovai Precision Tools', 'ashok.n@kovaiprecision.example', '+91-422-555-0223', 'CNC machining & export sales to EU automotive clients.', NOW() - INTERVAL '38 days'),
    ('Zoya Khan', 'Indigo Design Studio', 'zoya.khan@indigodesign.example', '+91-22-5550-0224', 'Creative agency managing enterprise brand retainers.', NOW() - INTERVAL '32 days'),
    ('Karthik Sundaram', 'Cauvery Renewables', 'karthik.s@cauveryrenew.example', '+91-44-5550-0225', 'Solar & wind EPC company; multi-crore project pipeline.', NOW() - INTERVAL '27 days'),
    ('Madhuri Kulkarni', 'Nakshatra EdTech', 'madhuri.k@nakshatraedu.example', '+91-20-5550-0226', 'K-12 & upskilling platform growing B2B school accounts.', NOW() - INTERVAL '22 days'),
    ('Siddhant Kapoor', 'Metro Realty Group', 'siddhant.k@metrorealty.example', '+91-120-555-0227', 'Commercial & residential developer with 6 active towers.', NOW() - INTERVAL '17 days'),
    ('Lata Krishnan', 'Dakshin Telecom', 'lata.k@dakshintelecom.example', '+91-40-5550-0228', 'Regional fiber & broadband provider for SMB parks.', NOW() - INTERVAL '12 days'),
    ('Rameshwar Joshi', 'Rajputana Mining Corp', 'ramesh.joshi@rajputanamining.example', '+91-294-555-0229', 'Bulk mineral supply chain with long procurement cycles.', NOW() - INTERVAL '7 days'),
    ('Aditi Chawla', 'UrbanNest Homes', 'aditi.chawla@urbannest.example', '+91-80-5550-0230', 'Managed co-living & interior turnkey services.', NOW() - INTERVAL '3 days');

-- =========================================================================
-- Deals: 80 total in realistic INR values (₹1.2L to ₹48.5L)
--   • 32 Won deals spread across ALL 6 months (total ₹6.63Cr)
--     - m-5: 4 deals, ₹65.0L
--     - m-4: 5 deals, ₹95.5L
--     - m-3: 4 deals, ₹78.0L  (realistic dip)
--     - m-2: 6 deals, ₹1.25Cr
--     - m-1: 6 deals, ₹1.38Cr
--     - m-0: 7 deals, ₹1.62Cr (peak month!)
--   • 10 Lost deals (Win rate = 32 / 42 ≈ 76.2%)
--   • 38 Active pipeline deals (New: 12, Qualified: 10, Proposal: 9, Negotiation: 7)
-- =========================================================================
INSERT INTO
    deals (name, customer_id, amount, stage, expected_close, created_at)
VALUES
    -- -------------------- WON: 5 months ago (₹65,00,000 across 4 deals) --------------------
    ('Saffron POS Cloud Rollout', (SELECT id FROM customers WHERE email = 'meera.k@saffroncommerce.example'), 1850000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '6 days')::DATE, date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '1 day'),
    ('Hooghly ERP Data Bridge', (SELECT id FROM customers WHERE email = 'amitabh.sen@hooghlysteel.example'), 1420000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '14 days')::DATE, date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '3 days'),
    ('Malabar Export CRM Starter', (SELECT id FROM customers WHERE email = 'divya.menon@malabarexports.example'), 980000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '19 days')::DATE, date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '5 days'),
    ('BharatPay Settlement Suite', (SELECT id FROM customers WHERE email = 'rakesh.gupta@bharatpay.example'), 2250000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '25 days')::DATE, date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '9 days'),

    -- -------------------- WON: 4 months ago (₹95,50,000 across 5 deals) --------------------
    ('Apollo Lab Network Licensing', (SELECT id FROM customers WHERE email = 'sunita.reddy@apollodiag.example'), 2800000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '5 days')::DATE, date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '1 day'),
    ('Acme Cloud Annual Renewal', (SELECT id FROM customers WHERE email = 'rachel.green@acmecloud.example'), 1650000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '11 days')::DATE, date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '2 days'),
    ('Pune Auto Dealer Hub', (SELECT id FROM customers WHERE email = 'sanjay.d@puneauto.example'), 1200000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '16 days')::DATE, date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '4 days'),
    ('Meridian Core Platform License', (SELECT id FROM customers WHERE email = 'nadia.koury@meridian.example'), 3150000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '22 days')::DATE, date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '6 days'),
    ('Lakshmi Distributor Onboarding', (SELECT id FROM customers WHERE email = 'anjali.verma@lakshmitex.example'), 750000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '27 days')::DATE, date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '10 days'),

    -- -------------------- WON: 3 months ago (₹78,00,000 across 4 deals) --------------------
    ('Kaveri Tender Tracking Portal', (SELECT id FROM customers WHERE email = 'prakash.iyer@kaveriinfra.example'), 2100000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '7 days')::DATE, date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '1 day'),
    ('Arjun Cloud Enterprise Tier', (SELECT id FROM customers WHERE email = 'nitin.bansal@arjuncloud.example'), 1950000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '15 days')::DATE, date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '4 days'),
    ('Veda Field Force App', (SELECT id FROM customers WHERE email = 'suresh.pillai@vedapharma.example'), 2400000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '21 days')::DATE, date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '8 days'),
    ('Chola HNI Advisory Desk', (SELECT id FROM customers WHERE email = 'deepika.rao@cholawealth.example'), 1350000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '26 days')::DATE, date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '12 days'),

    -- -------------------- WON: 2 months ago (₹1,25,00,000 across 6 deals) --------------------
    ('DeepSea Telemetry Enterprise', (SELECT id FROM customers WHERE email = 'grace.hopper@deepsea.example'), 3500000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '4 days')::DATE, date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '1 day'),
    ('Gati Express Route Analytics', (SELECT id FROM customers WHERE email = 'manoj.kumar@gatiexpress.example'), 2250000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '9 days')::DATE, date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '2 days'),
    ('Titan Manufacturing Compliance', (SELECT id FROM customers WHERE email = 'victor.stone@titanmfg.example'), 1800000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '13 days')::DATE, date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '3 days'),
    ('Swadeshi Modern Trade CRM', (SELECT id FROM customers WHERE email = 'ritika.sharma@swadeshifoods.example'), 1450000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '18 days')::DATE, date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '5 days'),
    ('Cauvery EPC Bid Pipeline', (SELECT id FROM customers WHERE email = 'karthik.s@cauveryrenew.example'), 2600000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '23 days')::DATE, date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '7 days'),
    ('Indigo Retainer Management', (SELECT id FROM customers WHERE email = 'zoya.khan@indigodesign.example'), 900000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '27 days')::DATE, date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '11 days'),

    -- -------------------- WON: 1 month ago (₹1,38,00,000 across 6 deals) --------------------
    ('BharatPay Risk Engine Upgrade', (SELECT id FROM customers WHERE email = 'rakesh.gupta@bharatpay.example'), 4200000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '3 days')::DATE, date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '1 day'),
    ('Kovai EU Export Desk', (SELECT id FROM customers WHERE email = 'ashok.n@kovaiprecision.example'), 1600000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '8 days')::DATE, date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '2 days'),
    ('Metro Realty Lead Suite', (SELECT id FROM customers WHERE email = 'siddhant.k@metrorealty.example'), 2750000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '14 days')::DATE, date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '4 days'),
    ('Cedar Multi-Property Starter', (SELECT id FROM customers WHERE email = 'samir.haddad@cedarhotels.example'), 1250000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '18 days')::DATE, date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '6 days'),
    ('Nakshatra School Sales Hub', (SELECT id FROM customers WHERE email = 'madhuri.k@nakshatraedu.example'), 1900000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '22 days')::DATE, date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '8 days'),
    ('Emerald Lab Automation Pack', (SELECT id FROM customers WHERE email = 'owen.gallagher@emeraldbio.example'), 2100000.00, 'Won', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '26 days')::DATE, date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '10 days'),

    -- -------------------- WON: Current month (₹1,62,00,000 across 7 deals) --------------------
    ('Apollo Diagnostics Phase II', (SELECT id FROM customers WHERE email = 'sunita.reddy@apollodiag.example'), 3850000.00, 'Won', date_trunc('month', NOW())::DATE, date_trunc('month', NOW())),
    ('Saffron APAC Analytics Expansion', (SELECT id FROM customers WHERE email = 'meera.k@saffroncommerce.example'), 2400000.00, 'Won', LEAST(CURRENT_DATE, (date_trunc('month', NOW()) + INTERVAL '3 days')::DATE), date_trunc('month', NOW())),
    ('Nordic Vessel Telemetry Pack', (SELECT id FROM customers WHERE email = 'clara.jensen@nordicship.example'), 1550000.00, 'Won', LEAST(CURRENT_DATE, (date_trunc('month', NOW()) + INTERVAL '6 days')::DATE), date_trunc('month', NOW())),
    ('Meridian Multi-Region Enterprise', (SELECT id FROM customers WHERE email = 'nadia.koury@meridian.example'), 4500000.00, 'Won', LEAST(CURRENT_DATE, (date_trunc('month', NOW()) + INTERVAL '10 days')::DATE), date_trunc('month', NOW())),
    ('Dakshin SMB Fiber CRM', (SELECT id FROM customers WHERE email = 'lata.k@dakshintelecom.example'), 1150000.00, 'Won', LEAST(CURRENT_DATE, (date_trunc('month', NOW()) + INTERVAL '14 days')::DATE), date_trunc('month', NOW())),
    ('Rajputana Fleet Dispatch', (SELECT id FROM customers WHERE email = 'ramesh.joshi@rajputanamining.example'), 1800000.00, 'Won', LEAST(CURRENT_DATE, (date_trunc('month', NOW()) + INTERVAL '18 days')::DATE), date_trunc('month', NOW())),
    ('UrbanNest Co-Living Billing', (SELECT id FROM customers WHERE email = 'aditi.chawla@urbannest.example'), 950000.00, 'Won', LEAST(CURRENT_DATE, (date_trunc('month', NOW()) + INTERVAL '21 days')::DATE), date_trunc('month', NOW())),

    -- -------------------- LOST: 10 deals across last 6 months --------------------
    ('Silverline AdTech Sync', (SELECT id FROM customers WHERE email = 'julian.vance@silverline.example'), 850000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '5 months' + INTERVAL '20 days')::DATE, NOW() - INTERVAL '155 days'),
    ('Cedar Loyalty Module', (SELECT id FROM customers WHERE email = 'samir.haddad@cedarhotels.example'), 540000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '4 months' + INTERVAL '19 days')::DATE, NOW() - INTERVAL '128 days'),
    ('Hooghly Legacy Migration', (SELECT id FROM customers WHERE email = 'amitabh.sen@hooghlysteel.example'), 1600000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '12 days')::DATE, NOW() - INTERVAL '100 days'),
    ('Malabar Cold Chain Add-on', (SELECT id FROM customers WHERE email = 'divya.menon@malabarexports.example'), 620000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '3 months' + INTERVAL '24 days')::DATE, NOW() - INTERVAL '88 days'),
    ('Pune Auto Warranty Bot', (SELECT id FROM customers WHERE email = 'sanjay.d@puneauto.example'), 780000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '15 days')::DATE, NOW() - INTERVAL '65 days'),
    ('Oasis Legacy Archive', (SELECT id FROM customers WHERE email = 'tariq@oasisventures.example'), 490000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '2 months' + INTERVAL '26 days')::DATE, NOW() - INTERVAL '54 days'),
    ('Lakshmi Print Catalog', (SELECT id FROM customers WHERE email = 'anjali.verma@lakshmitex.example'), 310000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '10 days')::DATE, NOW() - INTERVAL '36 days'),
    ('Indigo Social Scheduler', (SELECT id FROM customers WHERE email = 'zoya.khan@indigodesign.example'), 280000.00, 'Lost', (date_trunc('month', NOW()) - INTERVAL '1 month' + INTERVAL '24 days')::DATE, NOW() - INTERVAL '22 days'),
    ('Swadeshi Warehouse Kiosk', (SELECT id FROM customers WHERE email = 'ritika.sharma@swadeshifoods.example'), 920000.00, 'Lost', CURRENT_DATE - 3, NOW() - INTERVAL '12 days'),
    ('Kovai Tooling App v1', (SELECT id FROM customers WHERE email = 'ashok.n@kovaiprecision.example'), 670000.00, 'Lost', CURRENT_DATE - 1, NOW() - INTERVAL '7 days'),

    -- -------------------- ACTIVE: Negotiation (7 deals) --------------------
    ('Titan ERP Global Integration', (SELECT id FROM customers WHERE email = 'victor.stone@titanmfg.example'), 4250000.00, 'Negotiation', CURRENT_DATE + 8, NOW() - INTERVAL '38 days'),
    ('Meridian EU Region Rollout', (SELECT id FROM customers WHERE email = 'nadia.koury@meridian.example'), 3600000.00, 'Negotiation', CURRENT_DATE + 10, NOW() - INTERVAL '32 days'),
    ('BharatPay Enterprise Fraud AI', (SELECT id FROM customers WHERE email = 'rakesh.gupta@bharatpay.example'), 4850000.00, 'Negotiation', CURRENT_DATE + 6, NOW() - INTERVAL '29 days'),
    ('Kaveri National Highways Suite', (SELECT id FROM customers WHERE email = 'prakash.iyer@kaveriinfra.example'), 3100000.00, 'Negotiation', CURRENT_DATE + 12, NOW() - INTERVAL '26 days'),
    ('Acme Seat Expansion (120 Users)', (SELECT id FROM customers WHERE email = 'rachel.green@acmecloud.example'), 1450000.00, 'Negotiation', CURRENT_DATE + 14, NOW() - INTERVAL '20 days'),
    ('Gati Cold-Chain Sensor Sync', (SELECT id FROM customers WHERE email = 'manoj.kumar@gatiexpress.example'), 2200000.00, 'Negotiation', CURRENT_DATE + 9, NOW() - INTERVAL '18 days'),
    ('Cauvery Solar Asset Tracker', (SELECT id FROM customers WHERE email = 'karthik.s@cauveryrenew.example'), 2750000.00, 'Negotiation', CURRENT_DATE + 15, NOW() - INTERVAL '16 days'),

    -- -------------------- ACTIVE: Proposal (9 deals) --------------------
    ('Emerald Lab Data Pipeline', (SELECT id FROM customers WHERE email = 'owen.gallagher@emeraldbio.example'), 1950000.00, 'Proposal', CURRENT_DATE + 21, NOW() - INTERVAL '28 days'),
    ('Saffron Checkout Optimization', (SELECT id FROM customers WHERE email = 'meera.k@saffroncommerce.example'), 2650000.00, 'Proposal', CURRENT_DATE + 18, NOW() - INTERVAL '24 days'),
    ('Veda National Rep Portal', (SELECT id FROM customers WHERE email = 'suresh.pillai@vedapharma.example'), 3200000.00, 'Proposal', CURRENT_DATE + 25, NOW() - INTERVAL '22 days'),
    ('Apollo Diagnostics Telehealth', (SELECT id FROM customers WHERE email = 'sunita.reddy@apollodiag.example'), 2900000.00, 'Proposal', CURRENT_DATE + 22, NOW() - INTERVAL '19 days'),
    ('Metro Realty Channel Partner Hub', (SELECT id FROM customers WHERE email = 'siddhant.k@metrorealty.example'), 2450000.00, 'Proposal', CURRENT_DATE + 28, NOW() - INTERVAL '17 days'),
    ('Arjun Cloud MSP Billing', (SELECT id FROM customers WHERE email = 'nitin.bansal@arjuncloud.example'), 1750000.00, 'Proposal', CURRENT_DATE + 20, NOW() - INTERVAL '15 days'),
    ('Chola Compliance Audit Suite', (SELECT id FROM customers WHERE email = 'deepika.rao@cholawealth.example'), 1600000.00, 'Proposal', CURRENT_DATE + 24, NOW() - INTERVAL '13 days'),
    ('Nakshatra Corporate L&D Pack', (SELECT id FROM customers WHERE email = 'madhuri.k@nakshatraedu.example'), 1350000.00, 'Proposal', CURRENT_DATE + 30, NOW() - INTERVAL '11 days'),
    ('DeepSea Offshore Connector', (SELECT id FROM customers WHERE email = 'grace.hopper@deepsea.example'), 2100000.00, 'Proposal', CURRENT_DATE + 26, NOW() - INTERVAL '9 days'),

    -- -------------------- ACTIVE: Qualified (10 deals) --------------------
    ('Nordic Fleet Tracking Suite', (SELECT id FROM customers WHERE email = 'clara.jensen@nordicship.example'), 2850000.00, 'Qualified', CURRENT_DATE + 40, NOW() - INTERVAL '22 days'),
    ('Hooghly Plant Inventory Sync', (SELECT id FROM customers WHERE email = 'amitabh.sen@hooghlysteel.example'), 2300000.00, 'Qualified', CURRENT_DATE + 36, NOW() - INTERVAL '20 days'),
    ('Malabar EU Customs Integration', (SELECT id FROM customers WHERE email = 'divya.menon@malabarexports.example'), 1400000.00, 'Qualified', CURRENT_DATE + 34, NOW() - INTERVAL '18 days'),
    ('Pune Auto Vendor Scorecard', (SELECT id FROM customers WHERE email = 'sanjay.d@puneauto.example'), 1150000.00, 'Qualified', CURRENT_DATE + 42, NOW() - INTERVAL '16 days'),
    ('Lakshmi B2B Self-Serve Store', (SELECT id FROM customers WHERE email = 'anjali.verma@lakshmitex.example'), 1650000.00, 'Qualified', CURRENT_DATE + 38, NOW() - INTERVAL '14 days'),
    ('Titan Compliance Add-on', (SELECT id FROM customers WHERE email = 'victor.stone@titanmfg.example'), 980000.00, 'Qualified', CURRENT_DATE + 45, NOW() - INTERVAL '12 days'),
    ('Swadeshi D2C Retention Engine', (SELECT id FROM customers WHERE email = 'ritika.sharma@swadeshifoods.example'), 1280000.00, 'Qualified', CURRENT_DATE + 35, NOW() - INTERVAL '10 days'),
    ('Dakshin Enterprise SLA Portal', (SELECT id FROM customers WHERE email = 'lata.k@dakshintelecom.example'), 1500000.00, 'Qualified', CURRENT_DATE + 44, NOW() - INTERVAL '8 days'),
    ('Rajputana Safety Audit App', (SELECT id FROM customers WHERE email = 'ramesh.joshi@rajputanamining.example'), 1900000.00, 'Qualified', CURRENT_DATE + 48, NOW() - INTERVAL '6 days'),
    ('Silverline Campaign Analytics', (SELECT id FROM customers WHERE email = 'julian.vance@silverline.example'), 890000.00, 'Qualified', CURRENT_DATE + 39, NOW() - INTERVAL '5 days'),

    -- -------------------- ACTIVE: New (12 deals) --------------------
    ('Oasis Portfolio Dashboard', (SELECT id FROM customers WHERE email = 'tariq@oasisventures.example'), 1750000.00, 'New', CURRENT_DATE + 60, NOW() - INTERVAL '12 days'),
    ('Cedar Multi-Property POS', (SELECT id FROM customers WHERE email = 'samir.haddad@cedarhotels.example'), 1420000.00, 'New', CURRENT_DATE + 55, NOW() - INTERVAL '11 days'),
    ('UrbanNest Tenant App', (SELECT id FROM customers WHERE email = 'aditi.chawla@urbannest.example'), 780000.00, 'New', CURRENT_DATE + 58, NOW() - INTERVAL '10 days'),
    ('Kovai CNC IoT Gateway', (SELECT id FROM customers WHERE email = 'ashok.n@kovaiprecision.example'), 1320000.00, 'New', CURRENT_DATE + 64, NOW() - INTERVAL '9 days'),
    ('Indigo Client Proofing Hub', (SELECT id FROM customers WHERE email = 'zoya.khan@indigodesign.example'), 450000.00, 'New', CURRENT_DATE + 52, NOW() - INTERVAL '8 days'),
    ('Saffron Loyalty Microservice', (SELECT id FROM customers WHERE email = 'meera.k@saffroncommerce.example'), 1120000.00, 'New', CURRENT_DATE + 62, NOW() - INTERVAL '7 days'),
    ('BharatPay Cross-Border FX', (SELECT id FROM customers WHERE email = 'rakesh.gupta@bharatpay.example'), 3400000.00, 'New', CURRENT_DATE + 70, NOW() - INTERVAL '6 days'),
    ('Kaveri Subcontractor Portal', (SELECT id FROM customers WHERE email = 'prakash.iyer@kaveriinfra.example'), 1850000.00, 'New', CURRENT_DATE + 66, NOW() - INTERVAL '5 days'),
    ('Gati Partner Onboarding Kit', (SELECT id FROM customers WHERE email = 'manoj.kumar@gatiexpress.example'), 690000.00, 'New', CURRENT_DATE + 54, NOW() - INTERVAL '4 days'),
    ('Cauvery Wind Farm Telemetry', (SELECT id FROM customers WHERE email = 'karthik.s@cauveryrenew.example'), 2500000.00, 'New', CURRENT_DATE + 72, NOW() - INTERVAL '3 days'),
    ('Nakshatra Campus Licensing', (SELECT id FROM customers WHERE email = 'madhuri.k@nakshatraedu.example'), 840000.00, 'New', CURRENT_DATE + 59, NOW() - INTERVAL '2 days'),
    ('Metro Realty Channel Analytics', (SELECT id FROM customers WHERE email = 'siddhant.k@metrorealty.example'), 1200000.00, 'New', CURRENT_DATE + 68, NOW() - INTERVAL '1 day');

-- =========================================================================
-- Activities: 45 total (3 overdue Pending, 16 upcoming Pending, 26 Completed)
-- =========================================================================
INSERT INTO
    activities (title, related_to, activity_type, due_at, status, created_by, created_at)
VALUES
    -- Overdue Pending (highlights overdue alert on Dashboard & Activities)
    ('Share final redlines with BharatPay legal', 'BharatPay Technologies', 'Email', NOW() - INTERVAL '2 days', 'Pending', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '6 days'),
    ('Call Titan VP regarding ERP rollout timeline', 'Titan Manufacturing', 'Call', NOW() - INTERVAL '1 day', 'Pending', (SELECT id FROM users WHERE email = 'rohan.verma@crm-demo.io'), NOW() - INTERVAL '5 days'),
    ('Upload security compliance pack for Kaveri', 'Kaveri Infra Group', 'Task', NOW() - INTERVAL '14 hours', 'Pending', (SELECT id FROM users WHERE email = 'vikram.malhotra@crm-demo.io'), NOW() - INTERVAL '4 days'),

    -- Upcoming Pending (keeps Follow-ups panel full and actionable)
    ('Contract negotiation sync with Meridian', 'Meridian FinTech', 'Meeting', NOW() + INTERVAL '5 hours', 'Pending', (SELECT id FROM users WHERE email = 'elena.rostova@crm-demo.io'), NOW() - INTERVAL '3 days'),
    ('Prepare GST-compliant quote for Cauvery', 'Cauvery Renewables', 'Task', NOW() + INTERVAL '1 day', 'Pending', (SELECT id FROM users WHERE email = 'priya.nair@crm-demo.io'), NOW() - INTERVAL '2 days'),
    ('Follow-up call on Gati Cold-Chain pilot', 'Gati Express Freight', 'Call', NOW() + INTERVAL '1 day 6 hours', 'Pending', (SELECT id FROM users WHERE email = 'arjun.menon@crm-demo.io'), NOW() - INTERVAL '2 days'),
    ('Send case studies to Apollo telehealth team', 'Apollo Diagnostics Labs', 'Email', NOW() + INTERVAL '2 days', 'Pending', (SELECT id FROM users WHERE email = 'sneha.kulkarni@crm-demo.io'), NOW() - INTERVAL '2 days'),
    ('Pricing walkthrough for Saffron Checkout', 'Saffron Commerce', 'Meeting', NOW() + INTERVAL '3 days', 'Pending', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '1 day'),
    ('Follow-up email on Nordic Fleet proposal', 'Nordic Shipping Co', 'Email', NOW() + INTERVAL '3 days 8 hours', 'Pending', (SELECT id FROM users WHERE email = 'marcus.vance@crm-demo.io'), NOW() - INTERVAL '2 days'),
    ('Verify Veda Pharma sandbox credentials', 'Veda Pharma Labs', 'Task', NOW() + INTERVAL '4 days', 'Pending', (SELECT id FROM users WHERE email = 'vikram.malhotra@crm-demo.io'), NOW() - INTERVAL '1 day'),
    ('Discovery call with Zenith FinCorp', 'Zenith FinCorp', 'Call', NOW() + INTERVAL '5 days', 'Pending', (SELECT id FROM users WHERE email = 'rohan.verma@crm-demo.io'), NOW() - INTERVAL '1 day'),
    ('Demo walkthrough for Oasis Ventures', 'Oasis Ventures', 'Meeting', NOW() + INTERVAL '6 days', 'Pending', (SELECT id FROM users WHERE email = 'marcus.vance@crm-demo.io'), NOW() - INTERVAL '1 day'),
    ('Quarterly business review with DeepSea', 'DeepSea Telemetry', 'Meeting', NOW() + INTERVAL '7 days', 'Pending', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '2 days'),
    ('Check renewal terms for Acme Cloud', 'Acme Cloud Corp', 'Call', NOW() + INTERVAL '8 days', 'Pending', (SELECT id FROM users WHERE email = 'elena.rostova@crm-demo.io'), NOW() - INTERVAL '1 day'),
    ('Send onboarding deck to UrbanNest', 'UrbanNest Homes', 'Email', NOW() + INTERVAL '9 days', 'Pending', (SELECT id FROM users WHERE email = 'sneha.kulkarni@crm-demo.io'), NOW() - INTERVAL '10 hours'),
    ('Prepare ROI calculator for Metro Realty', 'Metro Realty Group', 'Task', NOW() + INTERVAL '10 days', 'Pending', (SELECT id FROM users WHERE email = 'arjun.menon@crm-demo.io'), NOW() - INTERVAL '8 hours'),
    ('Technical scoping with Indus Cloud Systems', 'Indus Cloud Systems', 'Call', NOW() + INTERVAL '12 days', 'Pending', (SELECT id FROM users WHERE email = 'priya.nair@crm-demo.io'), NOW() - INTERVAL '6 hours'),
    ('Executive briefing with Chola Wealth CFO', 'Chola Wealth Advisors', 'Meeting', NOW() + INTERVAL '14 days', 'Pending', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '4 hours'),
    ('Audit Nakshatra campus deployment checklist', 'Nakshatra EdTech', 'Task', NOW() + INTERVAL '16 days', 'Pending', (SELECT id FROM users WHERE email = 'rohan.verma@crm-demo.io'), NOW() - INTERVAL '2 hours'),

    -- Completed (rich recent activity feed & history)
    ('Signed SOW uploaded for Meridian Enterprise', 'Meridian FinTech', 'Task', NOW() - INTERVAL '2 hours', 'Completed', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '3 hours'),
    ('Kickoff call with Apollo Phase II team', 'Apollo Diagnostics Labs', 'Call', NOW() - INTERVAL '1 day', 'Completed', (SELECT id FROM users WHERE email = 'sneha.kulkarni@crm-demo.io'), NOW() - INTERVAL '1 day'),
    ('Sent welcome kit to UrbanNest Homes', 'UrbanNest Homes', 'Email', NOW() - INTERVAL '2 days', 'Completed', (SELECT id FROM users WHERE email = 'priya.nair@crm-demo.io'), NOW() - INTERVAL '2 days'),
    ('Completed POC review with Rajputana Mining', 'Rajputana Mining Corp', 'Meeting', NOW() - INTERVAL '3 days', 'Completed', (SELECT id FROM users WHERE email = 'vikram.malhotra@crm-demo.io'), NOW() - INTERVAL '3 days'),
    ('Provisioned Dakshin Telecom admin workspace', 'Dakshin Telecom', 'Task', NOW() - INTERVAL '4 days', 'Completed', (SELECT id FROM users WHERE email = 'arjun.menon@crm-demo.io'), NOW() - INTERVAL '4 days'),
    ('Discovery call with Sophia Chen', 'Vertex Robotics', 'Call', NOW() - INTERVAL '5 days', 'Completed', (SELECT id FROM users WHERE email = 'priya.nair@crm-demo.io'), NOW() - INTERVAL '6 days'),
    ('Send Titan ERP security questionnaire', 'Titan Manufacturing', 'Email', NOW() - INTERVAL '6 days', 'Completed', (SELECT id FROM users WHERE email = 'marcus.vance@crm-demo.io'), NOW() - INTERVAL '7 days'),
    ('Demo for Hooghly plant operations head', 'Hooghly Steel & Alloys', 'Meeting', NOW() - INTERVAL '8 days', 'Completed', (SELECT id FROM users WHERE email = 'rohan.verma@crm-demo.io'), NOW() - INTERVAL '9 days'),
    ('Archive lost deal notes for Swadeshi Kiosk', 'Swadeshi Foods Co', 'Task', NOW() - INTERVAL '9 days', 'Completed', (SELECT id FROM users WHERE email = 'sneha.kulkarni@crm-demo.io'), NOW() - INTERVAL '10 days'),
    ('Commercial review with Emerald BioTech', 'Emerald BioTech', 'Meeting', NOW() - INTERVAL '11 days', 'Completed', (SELECT id FROM users WHERE email = 'elena.rostova@crm-demo.io'), NOW() - INTERVAL '12 days'),
    ('Shared invoice schedule with BharatPay', 'BharatPay Technologies', 'Email', NOW() - INTERVAL '13 days', 'Completed', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '14 days'),
    ('Intro call with Kaveri Logistics lead', 'Kaveri Logistics', 'Call', NOW() - INTERVAL '15 days', 'Completed', (SELECT id FROM users WHERE email = 'arjun.menon@crm-demo.io'), NOW() - INTERVAL '16 days'),
    ('Send onboarding guide to Cedar Hospitality', 'Cedar Hospitality', 'Email', NOW() - INTERVAL '17 days', 'Completed', (SELECT id FROM users WHERE email = 'elena.rostova@crm-demo.io'), NOW() - INTERVAL '18 days'),
    ('Field rep migration sync with Veda Pharma', 'Veda Pharma Labs', 'Meeting', NOW() - INTERVAL '19 days', 'Completed', (SELECT id FROM users WHERE email = 'vikram.malhotra@crm-demo.io'), NOW() - INTERVAL '20 days'),
    ('Completed GST billing setup for Malabar', 'Malabar Exports Ltd', 'Task', NOW() - INTERVAL '21 days', 'Completed', (SELECT id FROM users WHERE email = 'priya.nair@crm-demo.io'), NOW() - INTERVAL '22 days'),
    ('Pricing check-in with Pune Auto OEM team', 'Pune Auto Components', 'Call', NOW() - INTERVAL '24 days', 'Completed', (SELECT id FROM users WHERE email = 'rohan.verma@crm-demo.io'), NOW() - INTERVAL '25 days'),
    ('API throughput review with DeepSea', 'DeepSea Telemetry', 'Meeting', NOW() - INTERVAL '27 days', 'Completed', (SELECT id FROM users WHERE email = 'marcus.vance@crm-demo.io'), NOW() - INTERVAL '28 days'),
    ('Delivered compliance brief to Chola Wealth', 'Chola Wealth Advisors', 'Email', NOW() - INTERVAL '30 days', 'Completed', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '31 days'),
    ('Archive lost deal notes for Silverline', 'Silverline Media', 'Task', NOW() - INTERVAL '34 days', 'Completed', (SELECT id FROM users WHERE email = 'vikram.malhotra@crm-demo.io'), NOW() - INTERVAL '35 days'),
    ('Onboarded Lakshmi Textiles regional managers', 'Lakshmi Textiles', 'Meeting', NOW() - INTERVAL '38 days', 'Completed', (SELECT id FROM users WHERE email = 'sneha.kulkarni@crm-demo.io'), NOW() - INTERVAL '39 days'),
    ('Kickoff call with Acme Cloud', 'Acme Cloud Corp', 'Call', NOW() - INTERVAL '42 days', 'Completed', (SELECT id FROM users WHERE email = 'elena.rostova@crm-demo.io'), NOW() - INTERVAL '43 days'),
    ('Sent annual usage recap to Arjun Cloud', 'Arjun Cloud Infra', 'Email', NOW() - INTERVAL '46 days', 'Completed', (SELECT id FROM users WHERE email = 'vikram.malhotra@crm-demo.io'), NOW() - INTERVAL '47 days'),
    ('Finalized SLA addendum with Gati Express', 'Gati Express Freight', 'Task', NOW() - INTERVAL '50 days', 'Completed', (SELECT id FROM users WHERE email = 'arjun.menon@crm-demo.io'), NOW() - INTERVAL '51 days'),
    ('Initial discovery with Kovai Precision', 'Kovai Precision Tools', 'Call', NOW() - INTERVAL '54 days', 'Completed', (SELECT id FROM users WHERE email = 'rohan.verma@crm-demo.io'), NOW() - INTERVAL '55 days'),
    ('Shared reference deck with Indigo Design', 'Indigo Design Studio', 'Email', NOW() - INTERVAL '58 days', 'Completed', (SELECT id FROM users WHERE email = 'priya.nair@crm-demo.io'), NOW() - INTERVAL '59 days'),
    ('QBR prep checklist for Metro Realty', 'Metro Realty Group', 'Task', NOW() - INTERVAL '62 days', 'Completed', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '63 days');

-- =========================================================================
-- Reports: 10 diverse saved snapshots (includes format column for pre-0004)
-- =========================================================================
INSERT INTO
    reports (title, date_from, date_to, format, created_by, created_at)
VALUES
    ('6-Month Executive Revenue Overview', (date_trunc('month', NOW()) - INTERVAL '5 months')::DATE, CURRENT_DATE, 'CSV', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '1 day'),
    ('Current Month Deal Pipeline Snapshot', date_trunc('month', NOW())::DATE, CURRENT_DATE, 'CSV', (SELECT id FROM users WHERE email = 'rohan.verma@crm-demo.io'), NOW() - INTERVAL '2 days'),
    ('Last Month Closed-Won Ledger', (date_trunc('month', NOW()) - INTERVAL '1 month')::DATE, (date_trunc('month', NOW()) - INTERVAL '1 day')::DATE, 'CSV', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '4 days'),
    ('Weekly Sales Forecast', CURRENT_DATE - 7, CURRENT_DATE, 'PDF', (SELECT id FROM users WHERE email = 'priya.nair@crm-demo.io'), NOW() - INTERVAL '6 days'),
    ('Outbound Lead Source Breakdown', CURRENT_DATE - 90, CURRENT_DATE, 'CSV', (SELECT id FROM users WHERE email = 'vikram.malhotra@crm-demo.io'), NOW() - INTERVAL '9 days'),
    ('Monthly Lead Conversion Report', CURRENT_DATE - 30, CURRENT_DATE, 'PDF', (SELECT id FROM users WHERE email = 'marcus.vance@crm-demo.io'), NOW() - INTERVAL '12 days'),
    ('Enterprise Customer Activity Log', CURRENT_DATE - 60, CURRENT_DATE, 'CSV', (SELECT id FROM users WHERE email = 'elena.rostova@crm-demo.io'), NOW() - INTERVAL '16 days'),
    ('Q3-Q4 Regional Pipeline Comparison', (date_trunc('month', NOW()) - INTERVAL '4 months')::DATE, (date_trunc('month', NOW()) - INTERVAL '1 month')::DATE, 'PDF', (SELECT id FROM users WHERE email = 'sneha.kulkarni@crm-demo.io'), NOW() - INTERVAL '22 days'),
    ('Mid-Year Win/Loss Analysis', (date_trunc('month', NOW()) - INTERVAL '5 months')::DATE, (date_trunc('month', NOW()) - INTERVAL '2 months')::DATE, 'CSV', (SELECT id FROM users WHERE email = 'arjun.menon@crm-demo.io'), NOW() - INTERVAL '30 days'),
    ('APAC & India Growth Export', (date_trunc('month', NOW()) - INTERVAL '3 months')::DATE, CURRENT_DATE, 'CSV', (SELECT id FROM users WHERE email = 'ananya.sharma@crm-demo.io'), NOW() - INTERVAL '38 days');
