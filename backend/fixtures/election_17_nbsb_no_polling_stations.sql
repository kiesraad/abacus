-- NBSB (nationaal briefstembureau) election without postal polling stations (BSBs)
INSERT INTO elections (id, name, official_name, committee_category, counting_method, election_id, location,
                       authority_id, authority_name, authority_region, district, domain, category, sub_category,
                       number_of_seats, number_of_voters, election_date, nomination_date, political_groups)
VALUES (17, 'Tweede Kamer 2025', 'Tweede Kamer der Staten-Generaal 2025', 'NBSB',
        null, 'TK2025', 'NBSB', '9010', 'NBSB', 'NBSB',
        '{"district":"Specific","name":"''s-Gravenhage","key":{"category":"ElectoralDistrict","number":12},"roman_numerals":false,"frisian_export_allowed":false}',
        null, 'HouseOfRepresentatives', 'TK', 150, 133589, '2025-10-29', '2025-09-15',
        '[]');

INSERT INTO committee_sessions (id, number, election_id, location, start_date_time)
VALUES (1701, 1, 17, '', NULL);
