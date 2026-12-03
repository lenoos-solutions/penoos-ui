// Module worker entry for penoos-ui-pdf-services. Copy this file next to the app's wasm-bindgen
// output (its `--target web` glue), then point `WorkerServices::new` at this file's URL.
// Replace `your_app.js` with the name of that glue file.
import init, { pdf_worker_main } from './your_app.js';

await init();
pdf_worker_main();
