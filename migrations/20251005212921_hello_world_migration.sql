/**
 * Migration: 20251005210129_hello_world_migration.sql
 * Description: Create greetings table and insert initial greeting
 */
CREATE TABLE IF NOT EXISTS greetings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    message TEXT NOT NULL
);

INSERT INTO greetings (message) VALUES ('Hello, world!');