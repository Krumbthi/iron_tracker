-- Custom enum types
CREATE TYPE muscle_group AS ENUM ('chest', 'back', 'shoulders', 'legs', 'arms', 'core');
CREATE TYPE equipment AS ENUM ('barbell', 'dumbbell', 'machine', 'cable', 'bodyweight', 'kettlebell', 'band');
CREATE TYPE exercise_type AS ENUM ('compound', 'isolation');
CREATE TYPE session_status AS ENUM ('in_progress', 'completed', 'abandoned');
CREATE TYPE set_type AS ENUM ('warmup', 'working', 'dropset', 'failure');
CREATE TYPE pr_type AS ENUM ('max_weight', 'max_reps', 'max_volume');
CREATE TYPE metric_type AS ENUM ('bodyweight', 'body_fat', 'chest', 'waist', 'arms', 'legs');

-- Enable uuid extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email TEXT NOT NULL UNIQUE,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Exercises
CREATE TABLE exercises (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name TEXT NOT NULL,
    muscle_group muscle_group NOT NULL,
    equipment equipment NOT NULL,
    exercise_type exercise_type NOT NULL,
    instructions TEXT,
    is_custom BOOLEAN NOT NULL DEFAULT false,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Workout Templates
CREATE TABLE workout_templates (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Template Exercises (join table)
CREATE TABLE template_exercises (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    template_id UUID NOT NULL REFERENCES workout_templates(id) ON DELETE CASCADE,
    exercise_id UUID NOT NULL REFERENCES exercises(id) ON DELETE CASCADE,
    order_index INTEGER NOT NULL,
    target_sets INTEGER NOT NULL,
    target_reps INTEGER NOT NULL,
    notes TEXT
);

-- Workout Sessions
CREATE TABLE workout_sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    template_id UUID REFERENCES workout_templates(id) ON DELETE SET NULL,
    name TEXT,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at TIMESTAMPTZ,
    duration_minutes INTEGER,
    notes TEXT,
    status session_status NOT NULL DEFAULT 'in_progress'
);

-- Exercise Sets
CREATE TABLE exercise_sets (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    session_id UUID NOT NULL REFERENCES workout_sessions(id) ON DELETE CASCADE,
    exercise_id UUID NOT NULL REFERENCES exercises(id) ON DELETE CASCADE,
    set_number INTEGER NOT NULL,
    set_type set_type NOT NULL DEFAULT 'working',
    weight_kg DECIMAL,
    reps INTEGER,
    rpe DECIMAL,
    rir INTEGER,
    completed_at TIMESTAMPTZ
);

-- Personal Records
CREATE TABLE personal_records (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    exercise_id UUID NOT NULL REFERENCES exercises(id) ON DELETE CASCADE,
    pr_type pr_type NOT NULL,
    value DECIMAL NOT NULL,
    achieved_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    session_id UUID REFERENCES workout_sessions(id) ON DELETE SET NULL
);

-- Body Metrics
CREATE TABLE body_metrics (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    metric_type metric_type NOT NULL,
    value DECIMAL NOT NULL,
    unit TEXT NOT NULL DEFAULT 'kg',
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
