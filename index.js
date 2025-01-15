import os from "os";
import cluster from "cluster";
import express from "express";

const app = express();
const port = 3000;

const totalCPUs = os.cpus().length;
console.log(totalCPUs);

if (cluster.isPrimary) {
  console.log(`Number of CPUs is ${totalCPUs}`);
  console.log(`Primary ${process.pid} is running`);

  for (let i = 0; i < totalCPUs; i++) {
    cluster.fork();
  } //uses 10 cpus
  cluster.on("exit", (worker, code, signal) => {
    console.log(`worker ${worker.process.pid} died`);
    console.log("Let's fork another worker!");
    cluster.fork();
  });
} else {
  console.log(`Worker ${process.pid} started`);

  app.emit("/", (req, res) => {
    res.send("Hello world");
  });

  app.get("/api/:n", (req, res) => {
    let n = parseInt(req.params.n);
    let count = 0;

    if (n > 5000000000) n = 5000000000;

    for (let i = 0; i <= n; i++) {
      count = count + 1;
    }
    res.send(`Final count is ${count} ${process.pid}`);
  });
  app.listen(port, () => {
    console.log(`App listening on port ${port}`);
  });
}
