.PHONY: db api web test up down

db:
	docker compose up -d postgres

api:
	cd Backend && cargo run

web:
	cd Frontend && npm run dev

test:
	cd Backend && cargo test
	cd Frontend && npm test

up:
	docker compose up --build -d

down:
	docker compose down
