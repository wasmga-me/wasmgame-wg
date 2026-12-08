onClipEvent(load){
   function maketargetList(numOfTiles, numOfObstakels)
   {
      i = 0;
      while(i < numOfTiles)
      {
         gTargetList[i] = String(_root._currentframe - 1 add "brick" + (i + 1));
         i++;
      }
      i = 0;
      while(i < numOfObstakels)
      {
         obstakelList[i] = String(_root._currentframe - 1 add "hindernis" + (i + 1));
         i++;
      }
   }
   this.swapDepths(100);
   vx = 0;
   vy = -5;
   originvx = 0;
   originvy = -5;
   originx = _X;
   originy = _Y;
   gTargetList = [];
   obstakelList = [];
   this._visible = false;
}
