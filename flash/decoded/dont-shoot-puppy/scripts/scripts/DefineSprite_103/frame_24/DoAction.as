function puphesit()
{
   clearInterval(puphesittime);
   gotoAndStop("hesit2");
   play();
}
wait = 1000 * Math.round(random(2));
puphesittime = setInterval(puphesit,wait);
