INSERT INTO users (id, username, fullname, role, password_hash, needs_password_change, last_activity_at)
-- Passwords:
-- admin1: 'Admin1Password01'
-- admin2: 'Admin2Password01'
-- coordinator1: 'Coordinator1Password01'
-- coordinator2: 'Coordinator2Password01'
-- typist1: 'Typist1Password01'
-- typist2: 'Typist2Password02'
-- coordinator3: 'Coordinator3Password03'
-- coordinator4: 'Coordinator4Password04'
-- typist3: 'Typist3Password03'
-- typist4: 'Typist4Password04'
-- coordinator5: 'Coordinator5Password05'
-- coordinator6: 'Coordinator6Password06'
-- typist5: 'Typist5Password05'
-- typist6: 'Typist6Password06'
-- coordinator7: 'Coordinator7Password07'
-- coordinator8: 'Coordinator8Password08'
-- typist7: 'Typist7Password07'
-- typist8: 'Typist8Password08'
VALUES (1, 'admin1', 'Sanne Molenaar', 'administrator', '$argon2id$v=19$m=19456,t=2,p=1$trZGY1jE5OSpt+NG9NvY1w$vofrcEyML5A70ZR6EhwdqfLsv81DjkYMJvgXeKFLqQ4', false, CURRENT_TIMESTAMP),
       (2, 'admin2', 'Jef van Reybrouck', 'administrator', '$argon2id$v=19$m=19456,t=2,p=1$T3GsSA2b0DoADC99nNvUiQ$aFbvgSyHJwEly0s88XypgceNNXtJVhBmCD5Eu9/xD7I', false, CURRENT_TIMESTAMP),
       (3, 'coordinator1', 'Mohammed van der Velden', 'coordinator_gsb', '$argon2id$v=19$m=19456,t=2,p=1$D6QmytaEld06P+sZ1p5osg$RqPv1nE7sosIeEoAl9wA96dC1R9RTO9om9aOYZPi3iw', false, NULL),
       (4, 'coordinator2', 'Mei Chen', 'coordinator_gsb', '$argon2id$v=19$m=19456,t=2,p=1$woqeLdtLDDF6BYkGKx+G3w$OpwuIwdiQoLVZxvPwmH6y0AEw+ntG45SSghhchzgtZY', false, NULL),
       (5, 'typist1', 'Sam Kuijpers', 'typist_gsb', '$argon2id$v=19$m=19456,t=2,p=1$xQo7+6SEm9qRdViNg3/hsg$nA926/HWrQfih8xx5NPR5PXvtE2DqndImHiPWP7HDdQ', false, NULL),
       (6, 'typist2', 'Aliyah van den Berg', 'typist_gsb', '$argon2id$v=19$m=19456,t=2,p=1$5sNjyikhzF20KjO+UCvUdQ$4QIl7i3U9f7bn0OL2XxXiJh5ZNMy05JVro/3FiU35fo', false, NULL),
       (7, 'coordinator3', 'John Doe', 'coordinator_csb', '$argon2id$v=19$m=19456,t=2,p=1$xy1C66/T3FaLHuvcA9hFKg$3SYm29uxBqHDY2nJjm1vC130lIBOC/pNcid4aqF/9qs', false, NULL),
       (8, 'coordinator4', 'Jane Doe', 'coordinator_csb', '$argon2id$v=19$m=19456,t=2,p=1$RKS2dISB4DeyPS6uz+h83g$R6Q8fWkF8L2H0wmqwkT3zsAGSL3JiOyGhAp402gxp9g', false, NULL),
       (9, 'typist3', 'Henry Smith', 'typist_csb', '$argon2id$v=19$m=19456,t=2,p=1$C4oIGknbccexw5jrLQJfNA$V9FrzbtEnuBv+lOAV9AtiHSo/u7y/FMGfekA3PS4zNs', false, NULL),
       (10, 'typist4', 'Alice Smith', 'typist_csb', '$argon2id$v=19$m=19456,t=2,p=1$jQfNR2cC7cwOL9ZDaMOArw$lPfXNrk0T3bAyzkKzM28JsuE4xt+2+qXPRhswl+FrhQ', false, NULL),
       (11, 'coordinator5', 'Rolien Aaftink', 'coordinator_hsb', '$argon2id$v=19$m=19456,t=2,p=1$Q0i3bcOjsJGYofuBeiMqUw$c7P+Q+p9czzdNYmEsMSZALguZJjImUIRI+SQWS3O5VE', false, NULL),
       (12, 'coordinator6', 'Stefan Borger', 'coordinator_hsb', '$argon2id$v=19$m=19456,t=2,p=1$nr8HwBha0xSabUWgW7eQig$jGe0ybwwSK/te3Hd/HCtxboFOdQPhOpe/E72Q4c+Rh4', false, NULL),
       (13, 'typist5', 'Guust te Kiefte', 'typist_hsb', '$argon2id$v=19$m=19456,t=2,p=1$pvVUP2osh8PW9g4sF4IKqA$66JmMprJC6dPy9OpaTw2TWX7n1ywXhVZHoPhoufaxWc', false, NULL),
       (14, 'typist6', 'Trees Hensbergen', 'typist_hsb', '$argon2id$v=19$m=19456,t=2,p=1$Gxu7hahi/qI3LmTxiSQE9w$gcp7uvWUvq3mMtyESqzWIs07ozU+DaTEr51MGP3iqTA', false, NULL),
       (15, 'coordinator7', 'Laurens-Jan Gunnemans', 'coordinator_nbsb', '$argon2id$v=19$m=19456,t=2,p=1$stW5pjEJygXQ1UTzcHgmxg$O0XIdd2kxIIaKn3t+qv4QE/sGuVHKL3vZgADumy8V48', false, NULL),
       (16, 'coordinator8', 'Lotje Stoevenbelt', 'coordinator_nbsb', '$argon2id$v=19$m=19456,t=2,p=1$5chR6OjV0PhrrpaGk0pwxg$oflv418Mc2galb/JMCF4u7V+xM+d5lOrn/12bid1QYM', false, NULL),
       (17, 'typist7', 'Rikkert Leussink', 'typist_nbsb', '$argon2id$v=19$m=19456,t=2,p=1$QKtuEGsnfQXnTqYOXa6MFQ$y/7keuFwu2JVFHYLpOZocXEKIQjwmgJ+a8NmmHXo7hU', false, NULL),
       (18, 'typist8', 'Carlijn Eijkenaar', 'typist_nbsb', '$argon2id$v=19$m=19456,t=2,p=1$flb7W9ObVPyOZYiithyrwQ$lr7SytrWjOvqb+3GckGFu0SeCSuPZeAT54S4QvlEW/8', false, NULL);
