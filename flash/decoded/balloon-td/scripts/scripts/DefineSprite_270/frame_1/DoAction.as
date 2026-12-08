function Refresh()
{
   if(_parent.td.currentTower.upgrade1)
   {
      upgrade1.hasbought._visible = true;
   }
   else
   {
      upgrade1.hasbought._visible = false;
   }
   if(_parent.td.currentTower.upgrade2)
   {
      upgrade2.hasbought._visible = true;
   }
   else
   {
      upgrade2.hasbought._visible = false;
   }
   if(_parent.td.currentTower.type == "super")
   {
      upgrade2._visible = false;
   }
   else
   {
      upgrade2._visible = true;
   }
   upgrade1.gotoAndStop(_parent.td.currentTower.type + "1");
   upgrade2.gotoAndStop(_parent.td.currentTower.type + "2");
   upgrade1.upgrade = _parent.td.currentTower.type + "1";
   upgrade2.upgrade = _parent.td.currentTower.type + "2";
   upgrade1.cost_txt.text = _parent.td.GetUpgradeCost(1);
   upgrade2.cost_txt.text = _parent.td.GetUpgradeCost(2);
   upgrade1.CheckAfford();
   upgrade2.CheckAfford();
}
var §\x01§ = 692;
var §\x0f§ = 1;
