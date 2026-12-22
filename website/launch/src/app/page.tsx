import Site from "../components/Site";
import { fetchGitHubStarsAtBuild } from "../components/githubStarsBuild";

export default async function Home() {
  return <Site stars={await fetchGitHubStarsAtBuild()} />;
}
