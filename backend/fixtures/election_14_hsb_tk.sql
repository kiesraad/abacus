INSERT INTO elections (id, name, official_name, committee_category, counting_method, election_id, location,
                       authority_id, authority_name, authority_region, district, domain, category, sub_category,
                       number_of_seats, number_of_voters, election_date, nomination_date, political_groups)
VALUES (14, 'Tweede Kamer 2025', 'Tweede Kamer der Staten-Generaal 2025', 'HSB',
        null, 'TK2025', '''s-Gravenveen', 'HSB2', '''s-Gravenveen', '''s-Gravenveen',
        '{"district":"Specific","name":"''s-Gravenveen","key":{"category":"ElectoralDistrict","number":2},"roman_numerals":false,"frisian_export_allowed":false}',
        null, 'HouseOfRepresentatives', 'TK', 150, 1, '2025-10-29', '2025-09-15',
        '[
                {"number":1,"registered_name":"Partijdige Partij","candidates":[{"number":1,"initials":"A.B.C.","first_name":"Annemieke","last_name":"Oorschot","locality":"Heemdamseburg","country_code":"NL","gender":"Female"},{"number":2,"initials":"K.","first_name":"Krisje","last_name_prefix":"de","last_name":"Blikkert","locality":"Heemdamseburgsebuurt","gender":"Female"},{"number":3,"initials":"G.H.O.","first_name":"George","last_name_prefix":"van","last_name":"Jaspers-Gezen","locality":"Heemdamseburg","gender":"Male"},{"number":4,"initials":"T.M.","first_name":"Teun","last_name":"Meulenkolk","locality":"Heemdamseburg","gender":"Male"},{"number":5,"initials":"L.","first_name":"Luc","last_name":"Katsma","locality":"Heemdamseburg","gender":"Male"},{"number":6,"initials":"M.","first_name":"Christine","last_name":"Blankenvoorde","locality":"Heemdamseburg","gender":"Female"},{"number":7,"initials":"S","first_name":"Salomon","last_name_prefix":"den","last_name":"Mateman","locality":"Heemdamseburg","gender":"Male"},{"number":8,"initials":"F.G.P.","first_name":"Fabio","last_name":"Oudenalder","locality":"Heemdamseburg","gender":"Male"},{"number":9,"initials":"I.","first_name":"Ishana","last_name_prefix":"den","last_name":"Wolbert","locality":"Heemdamseburg","gender":"Female"},{"number":10,"initials":"P.A.","first_name":"Patrik","last_name":"Hoven","locality":"Heemdamseburg","gender":"Male"},{"number":11,"initials":"J.M.H.","first_name":"Jorian","last_name":"Vredeveld","locality":"Heemdamseburg","gender":"Male"},{"number":12,"initials":"A.","first_name":"Arendina","last_name":"Cornelis","locality":"Heemdamseburg","gender":"Female"}]},
                {"number":2,"registered_name":"Lijst van de Kandidaten","candidates":[{"number":1,"initials":"C.P.M.","first_name":"Charèl","last_name_prefix":"van der","last_name":"Spek","locality":"Heemdamseburg","gender":"Female"},{"number":2,"initials":"W.P.","first_name":"Tjeu","last_name":"Arets","locality":"Heemdamseburg","gender":"Male"},{"number":3,"initials":"X.T.","first_name":"Xuan","last_name_prefix":"van den","last_name":"Arets","locality":"Heemdamseburg","gender":"Male"},{"number":4,"initials":"F.M.","first_name":"Frédérique","last_name_prefix":"van den","last_name":"Eijnden","locality":"Heemdamseburg","gender":"Female"}]},
                {"number":3,"registered_name":"Partij voor de Stemmer","candidates":[{"number":1,"initials":"M.O.","first_name":"Marcela","last_name":"Gopal","locality":"Heemdamseburg","gender":"Female"},{"number":2,"initials":"G.W.","first_name":"Giovani","last_name":"Wolfswinkel","locality":"Heemdamseburg","gender":"Male"}]}
           ]');

INSERT INTO committee_sessions (id, number, election_id, status, location, start_date_time)
VALUES (1401, 1, 14, 'data_entry', '', NULL);

INSERT INTO data_entries (id, state, updated_at)
VALUES (1401, '{"status":"Empty"}', '2025-12-05 09:15:00'),
       (1402, '{"status":"Empty"}', '2025-12-05 09:15:00');

INSERT INTO sub_committees (id, committee_session_id, data_entry_id, number, name,
                            category, authority_id, authority_name)
VALUES (1411, 1401, 1401, 125, 'Middelgein', 'GSB', '0125', 'Middelgein'),
       (1412, 1401, 1402, 126, '''s-Gravenveen', 'GSB', '0126', '''s-Gravenveen');
