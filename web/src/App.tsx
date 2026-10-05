import "./App.css";
import { WordSearchGenerator } from "@/components/WordSearchGenerator";

function App() {
  return (
    <>
      <header className="screen-only">
        <h1>Hello Wordsearch</h1>
      </header>
      <main>
        <WordSearchGenerator />
      </main>
    </>
  );
}

export default App;
