-- NBSB (nationaal briefstembureau) election with postal polling stations (BSBs) in preparation
INSERT INTO elections (id, name, official_name, committee_category, counting_method, election_id, location,
                       authority_id, authority_name, authority_region, district, domain, category, sub_category,
                       number_of_seats, number_of_voters, election_date, nomination_date, political_groups)
VALUES (16, 'Tweede Kamer 2025', 'Tweede Kamer der Staten-Generaal 2025', 'NBSB',
        null, 'TK2025', 'NBSB', '9010', 'NBSB', 'NBSB',
        '{"district":"Specific","name":"''s-Gravenhage","key":{"category":"ElectoralDistrict","number":12},"roman_numerals":false,"frisian_export_allowed":false}',
        null, 'HouseOfRepresentatives', 'TK', 150, 133589, '2025-10-29', '2025-09-15',
        '[]');

INSERT INTO committee_sessions (id, number, election_id, status, location, start_date_time)
VALUES (1601, 1, 16, 'in_preparation', '''s-Gravenhage', NULL);

INSERT INTO data_entries (id, state, updated_at)
VALUES (1601, '{"status":"Empty"}', '2025-10-29 21:00:00'),
       (1602, '{"status":"Empty"}', '2025-10-29 21:00:00');

INSERT INTO polling_stations (id, committee_session_id, prev_data_entry_id, data_entry_id, name, number, number_of_voters, polling_station_type, address,
                              postal_code, locality)
VALUES (1611, 1601, NULL, 1601, 'Land Aruba te Oranjestad', 1, NULL, NULL, '', '', ''),
       (1612, 1601, NULL, 1602, 'Land Curaçao te Willemstad', 2, NULL, NULL, '', '', '');
