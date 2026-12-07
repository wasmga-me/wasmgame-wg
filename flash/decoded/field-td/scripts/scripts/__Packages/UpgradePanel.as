class UpgradePanel extends MovieClip
{
   var desc;
   var panelDetails;
   var tower;
   var towerObject;
   var upgradeBar;
   var upgradeButton;
   var upgradeName;
   var upgradePanel;
   function UpgradePanel()
   {
      super();
      this._visible = false;
      this.upgradePanel._visible = false;
      active = false;
      this.filters = [new flash.filters.GlowFilter(16750848,0.8,10,10,2,3)];
   }
   function onEnterFrame()
   {
      if(this.upgradeBar._visible && this.tower)
      {
         this.ShowUpgrade();
      }
   }
   function Upgrade()
   {
      _root.game.UpgradeSelectedTower(false);
      this.panelDetails._visible = false;
      this.upgradeBar._visible = true;
      this.upgradeButton._visible = false;
      this.ShowUpgrade();
   }
   function CheckGold()
   {
      if(this._visible)
      {
         if(this.tower && this.tower.upTicks > 0)
         {
            this.upgradeButton._visible = false;
         }
         else if(_root.game.gold >= int(this.towerObject.cost) - this.tower.cost)
         {
            this.upgradeButton._visible = true;
         }
         else
         {
            this.upgradeButton._visible = false;
         }
      }
   }
   function ShowUpgrade()
   {
      if(this.tower && this.tower.upTicks > 0)
      {
         this.upgradeBar.SetPercentage(1 - this.tower.upTicks / this.tower.upTickTotal);
      }
      else
      {
         this.panelDetails._visible = true;
         this.upgradeBar._visible = false;
         this.upgradeButton._visible = true;
         _root.game.SelectCell(this.tower.topLeftCell.row,this.tower.topLeftCell.col);
      }
   }
   function GetSpeed(hr)
   {
      if(hr < 7)
      {
         return "very fast";
      }
      if(hr < 13)
      {
         return "fast";
      }
      if(hr < 37)
      {
         return "average";
      }
      if(hr < 61)
      {
         return "slow";
      }
      return "very slow";
   }
   function SetTower(oldTower, newTower)
   {
      this.tower = oldTower;
      this.towerObject = newTower;
      this.upgradeName.text = newTower.towerName;
      this.desc.text = newTower.desc;
      with(this.panelDetails)
      {
         cost.text = newTower.cost - oldTower.cost;
         damage.text = newTower.damage;
         range.text = newTower.range;
         speed.text = this.GetSpeed(newTower.hitRate);
      }
      this._visible = true;
      if(oldTower.upTicks > 0)
      {
         this.panelDetails._visible = false;
         this.upgradeBar._visible = true;
         this.ShowUpgrade();
      }
      else
      {
         this.panelDetails._visible = true;
         this.upgradeBar._visible = false;
      }
      this.CheckGold();
   }
   function Cancel()
   {
      this._visible = false;
      this.panelDetails._visible = true;
      this.upgradeBar._visible = false;
      this.upgradeButton._visible = true;
      this.tower = undefined;
      this.towerObject = undefined;
   }
}
