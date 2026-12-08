onClipEvent(load){
   scoreNum = _name.substring(12,_name.length);
   highscorenummer = scoreNum;
   highscorename = _root.highscoreclip["name_" add scoreNum];
   if(highscorename eq "")
   {
      highscorename = "--";
   }
   highscorescore = _root.highscoreclip["score_" add scoreNum];
   if(highscorescore eq "")
   {
      highscorescore = "--";
   }
   highscorelevel = _root.highscoreclip["my_level_" add scoreNum];
   if(highscorelevel eq "")
   {
      highscorelevel = "--";
   }
   this.ster.gotoAndStop(scoreNum);
}
