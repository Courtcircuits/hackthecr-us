<div align="center">
<img src="./images/logo.png" alt="Logo - hack the crous" width="200"/>
</br>
<a href="https://hackthecrous.com">Eat smart & hack the CR🍩US</a>
</div>

---

Hack the cr🍩us is an open-source project that aims to provide a useful website for students to find the best meals in their local university canteens.
For now, it provides a search engine, a list of meals and how close they are to each building of the university.

⚠️ This repository is not (yet) the live version of the project. This is a complete rewrite of the original project, which can be found [here](https://github.com/Courtcircuits/HackTheCrous.crawler). The live version is still available at [hackthecrous.com](https://hackthecrous.com), but it is not being updated anymore.

## Code base layout

The code base is organized into five main folders:

- **api** : the folder that contains the code for the API, which provides a headless HTTP interface to the data. It is built using axum.
- **scraper** : the folder that contains the code for the scraping logic, which is responsible for data collection and processing. It does indexation, data cleaning, HTML parsing. But also connects to open API's to feed the database with more data.
- **web** : the folder that contains the code for the web application.
- **core** : the folder that contains the shared code between the API and the scraper, such as the database models and some data processing logic.
- **cli** : this contains the code for `crousctl`, a command-line tool to administrate hack the crous but also to run the scraper from any machine.
- **crousty** : this contains the code for Hack The Crous discord bot. It is used to alert you if there are any new meals.

## Build the services (Docker way)

To build the services using Docker, you can use the following command:

- API
```bash
docker build -t htc-api -f api/Dockerfile .
```

- Scraper
```bash
docker build -t htc-scraper -f scraper/Dockerfile .
```

## Dev on hackthecrous

First you'll need to create your admin identity : 

```
cd cli
cargo run -- generate --user admin
```

Then get your public key from your config file and add it to the env variables of the api : 

```bash
yq -i '.server = "http://localhost:3001"' ~/.config/htc.yml

export ADMIN_PUBLIC_KEY="$(cat ~/.config/htc.yml | yq '.public_key_data')"
echo "ADMIN_PUBLIC_KEY=$ADMIN_PUBLIC_KEY" >> api/.env
```

side note: the more I'm writing this guy, the more I'm realizing that setting up that project is a pain in the ass...

Then run the migrations : 

```bash
sqlx run migrate
```

Then run the API like so :

```bash
cd api
cargo run
```

You might want to seed restaurants at this point. Just run : 

```bash
cd cli
cargo run -- restaurants --target Montpellier
```
