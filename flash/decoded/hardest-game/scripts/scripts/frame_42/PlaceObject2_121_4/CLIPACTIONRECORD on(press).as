on(press){
   var highscoreObject = new LoadVars();
   if(_root.nameText.length > 0)
   {
      highscoreObject.nameSend = _root.nameText;
   }
   else
   {
      highscoreObject.nameSend = "Unknown";
   }
   highscoreObject.scoreSend = _root.deaths;
   highscoreObject.send("http://www.snubbyland.com/highscores_theWorldsHardestGame.php","_blank","POST");
   _root.gotoAndStop("menu");
}
