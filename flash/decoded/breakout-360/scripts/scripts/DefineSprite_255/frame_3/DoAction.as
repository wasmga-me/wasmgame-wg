test_timeout = getTimer() / 1000;
if(sk_done eq "yes")
{
   sk_done = "no";
   highscorecomment = "";
   gotoAndPlay(5);
}
else if(test_timeout >= script_timeout)
{
   highscorecomment = "This script has timed out.";
   stop();
}
else
{
   if(highscorecomment eq "Loading....")
   {
      highscorecomment = "Loading";
   }
   else
   {
      highscorecomment += ".";
   }
   play();
}
