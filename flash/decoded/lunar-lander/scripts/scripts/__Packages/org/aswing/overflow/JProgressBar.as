class org.aswing.overflow.JProgressBar extends org.aswing.Component
{
   var addEventListener;
   var fireStateChanged;
   var icon;
   var indeterminate;
   var indeterminatePaintTimer;
   var isDisplayable;
   var model;
   var modelListener;
   var orientation;
   var repaint;
   var revalidate;
   var setName;
   var string;
   var uninstallIconWhenNextPaint;
   static var ON_STATE_CHANGED = org.aswing.Component.ON_STATE_CHANGED;
   static var HORIZONTAL = org.aswing.ASWingConstants.HORIZONTAL;
   static var VERTICAL = org.aswing.ASWingConstants.VERTICAL;
   function JProgressBar(orient, min, max)
   {
      super();
      this.setName("ProgressBar");
      if(orient == undefined)
      {
         orient = HORIZONTAL;
      }
      if(min == undefined)
      {
         min = 0;
      }
      if(max == undefined)
      {
         max = 100;
      }
      this.orientation = orient;
      this.model = new org.aswing.DefaultBoundedRangeModel(min,0,min,max);
      this.addListenerToModel();
      this.indeterminate = false;
      this.string = null;
      this.icon = undefined;
      this.indeterminatePaintTimer = new org.aswing.util.Timer(50);
      this.indeterminatePaintTimer.addActionListener(this.__indeterminateInterval,this);
      this.addEventListener(org.aswing.Component.ON_CREATED,this.__validateIndeterminateIntervalIfNecessary,this);
      this.addEventListener(org.aswing.Component.ON_DESTROY,this.__validateIndeterminateIntervalIfNecessary,this);
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.ProgressBarUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "ProgressBarUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicProgressBarUI;
   }
   function getModel()
   {
      return this.model;
   }
   function setModel(newModel)
   {
      var _loc2_ = this.model;
      if(this.model != null)
      {
         this.model.removeEventListener(this.modelListener);
      }
      this.model = newModel;
      if(this.model != null)
      {
         this.model.setExtent(0);
         this.addListenerToModel();
      }
   }
   function getIcon()
   {
      return this.icon;
   }
   function setIcon(icon)
   {
      if(this.icon != icon)
      {
         if(this.icon != null)
         {
            this.uninstallIconWhenNextPaint(this.icon);
         }
         this.icon = icon;
         this.repaint();
      }
   }
   function getString()
   {
      return this.string;
   }
   function setString(s)
   {
      if(this.string != s)
      {
         this.string = s;
         this.repaint();
      }
   }
   function getOrientation()
   {
      return this.orientation;
   }
   function setOrientation(newOrientation)
   {
      if(newOrientation != HORIZONTAL && newOrientation != VERTICAL)
      {
         newOrientation = HORIZONTAL;
      }
      if(this.orientation != newOrientation)
      {
         this.orientation = newOrientation;
         this.revalidate();
         this.repaint();
      }
   }
   function getPercentComplete()
   {
      var _loc2_ = this.model.getMaximum() - this.model.getMinimum();
      var _loc3_ = this.model.getValue();
      var _loc4_ = (_loc3_ - this.model.getMinimum()) / _loc2_;
      return _loc4_;
   }
   function getValue()
   {
      return this.getModel().getValue();
   }
   function getMinimum()
   {
      return this.getModel().getMinimum();
   }
   function getMaximum()
   {
      return this.getModel().getMaximum();
   }
   function setValue(n)
   {
      this.getModel().setValue(n);
   }
   function setMinimum(n)
   {
      this.getModel().setMinimum(n);
   }
   function setMaximum(n)
   {
      this.getModel().setMaximum(n);
   }
   function setIndeterminate(newValue)
   {
      this.indeterminate = newValue;
      this.__validateIndeterminateIntervalIfNecessary();
   }
   function isIndeterminate()
   {
      return this.indeterminate;
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(ON_STATE_CHANGED,func,obj);
   }
   function addListenerToModel()
   {
      this.modelListener = this.model.addChangeListener(this.__onModelStateChanged,this);
   }
   function __onModelStateChanged()
   {
      this.fireStateChanged();
   }
   function __indeterminateInterval()
   {
      this.repaint();
   }
   function __validateIndeterminateIntervalIfNecessary()
   {
      if(this.isDisplayable() && this.isIndeterminate())
      {
         if(!this.indeterminatePaintTimer.isRunning())
         {
            this.indeterminatePaintTimer.start();
         }
      }
      else if(this.indeterminatePaintTimer.isRunning())
      {
         this.indeterminatePaintTimer.stop();
      }
   }
}
