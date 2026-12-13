import "./App.css";
import { WordSearchGenerator } from "@/components/WordSearchGenerator";

function App() {
  return (
    <>
      <header className="screen-only">
        <div className="flex justify-center items-center">
          <h1 className="text-2xl font-bold tracking-tight m-4">Word Search Generator</h1>
        </div>
      </header>
      <main>
        <WordSearchGenerator />
      </main>
    </>
  );
}

export default App;
