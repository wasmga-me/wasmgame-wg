on(release){
   if(!_parent.isLoaded)
   {
      _parent.alertGen("Please wait for the list to load.");
   }
   else if(_parent.kcname.text.length == 0)
   {
      _parent.alertGen("Please enter your name to register your score.");
   }
   else if(_root.hiscore < _parent.scoreGrid.dataProvider[29].Score)
   {
      _parent.alertGen("Your score did not make the leaderboard.");
   }
   else if(_root.hiscore == _root.lastScore)
   {
      _parent.alertGen("Do not submit the same score more than once.");
   }
   else
   {
      _parent.loadScores(_parent.kcname.text,_parent.kcscore.text);
      _root.lastScore = _root.hiscore;
   }
}
