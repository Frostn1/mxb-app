import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { ActionBar } from "../src/Components/ModPage/ActionBar";

test("the byline keeps the author as a link between its dots, and drops empty parts", () => {
  const html = renderToStaticMarkup(
    <ActionBar
      image={null}
      title="Highland-Mx"
      meta={["Tracks", "", <button key="a">Macks Tracks</button>, null, "v1.2"]}
    />,
  );
  expect(html).toContain("Tracks · <button>Macks Tracks</button> · v1.2");
});
