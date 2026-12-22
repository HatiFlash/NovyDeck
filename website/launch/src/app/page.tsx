import Site from "../components/Site";
import { fetchGitHubStarsAtBuild } from "../components/githubStars";

export default async function Home() {
  return <Site stars={await fetchGitHubStarsAtBuild()} />;
}
