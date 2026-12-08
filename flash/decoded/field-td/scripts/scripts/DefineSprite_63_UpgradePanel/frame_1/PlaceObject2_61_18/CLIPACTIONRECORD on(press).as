on(press){
   if(_root.game.gameState == 1)
   {
      this._parent.Upgrade();
   }
   else if(_root.game.gameState < 2)
   {
      _root.game.UpgradeSelectedTower(true);
      _root.game.SelectCell(this._parent.tower.topLeftCell.row,this._parent.tower.topLeftCell.col);
   }
}
