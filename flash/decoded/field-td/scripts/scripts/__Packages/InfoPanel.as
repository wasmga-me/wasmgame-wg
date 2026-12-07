class InfoPanel extends MovieClip
{
   var close;
   var creep;
   var creepPanelDetails;
   var desc;
   var panelDetails;
   var sell;
   var tower;
   var towerBtn;
   var towerName;
   var towerObj;
   function InfoPanel()
   {
      super();
      this._visible = false;
      this.filters = [new flash.filters.GlowFilter(16750848,0.8,10,10,2,3)];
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
   function CheckGold()
   {
      if(this.towerObj)
      {
         if(this.towerObj.cost > _root.game.gold)
         {
            this.towerBtn.filters = [new flash.filters.GlowFilter(10027008,0.8,10,10,2,3)];
         }
         else
         {
            this.towerBtn.filters = [new flash.filters.GlowFilter(39168,0.8,10,10,2,3)];
         }
      }
   }
   function SetCreep(c)
   {
      this.tower = undefined;
      this.towerObj = undefined;
      this.towerBtn = undefined;
      this.creep = c;
      with(this.creepPanelDetails)
      {
         _visible = true;
         flying.text = !c.flying ? "No" : "Yes";
         immune.text = !c.immune ? "No" : "Yes";
         health.text = c.health;
         speed.text = c.speed;
      }
      this.towerName.text = (c.size != 150 ? "Creep" : "BOSS") + " Level " + c.level;
      this.desc.text = "";
      this.panelDetails._visible = false;
      this._visible = true;
      this.sell._visible = false;
      this.close._visible = true;
   }
   function onEnterFrame()
   {
      if(this.creep)
      {
         this.creepPanelDetails.health.text = this.creep.health;
      }
   }
   function SetTowerInfo(to, btn)
   {
      if(!this.tower && !this.creep)
      {
         with(this.panelDetails)
         {
            cost.text = to.cost;
            damage.text = to.damage;
            range.text = to.range;
            speed.text = this.GetSpeed(to.hitRate);
         }
         this.towerName.text = to.towerName;
         this.desc.text = to.desc;
         this._visible = true;
         this.sell._visible = false;
         this.close._visible = false;
         this.creepPanelDetails._visible = false;
         this.towerObj = to;
         this.towerBtn = btn;
      }
   }
   function CancelInfo()
   {
      if(!this.tower && !this.creep)
      {
         this._visible = false;
      }
   }
   function SetTower(t)
   {
      this.towerObj = undefined;
      this.towerBtn = undefined;
      this.creep = undefined;
      this.tower = t;
      with(this.panelDetails)
      {
         _visible = true;
         cost.text = t.cost;
         damage.text = t.damage;
         range.text = t.range;
         speed.text = this.GetSpeed(t.hitRate);
      }
      this.towerName.text = t.towerName;
      this.desc.text = t.desc;
      this.creepPanelDetails._visible = false;
      this._visible = true;
      this.close._visible = true;
      if(t.topLeftCell)
      {
         this.sell._visible = true;
         this.sell.msg.text = "sell for " + int(t.cost * 0.75);
      }
      else
      {
         this.sell._visible = false;
      }
   }
   function Cancel()
   {
      this._visible = false;
      this.tower = undefined;
      this.creep = undefined;
      this.towerObj = undefined;
      this.towerBtn = undefined;
   }
}
