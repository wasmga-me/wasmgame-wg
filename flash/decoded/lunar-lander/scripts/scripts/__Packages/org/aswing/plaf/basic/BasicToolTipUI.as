class org.aswing.plaf.basic.BasicToolTipUI extends org.aswing.plaf.ToolTipUI
{
   var labels;
   var tipListeners;
   static var toolTipUI;
   function BasicToolTipUI()
   {
      super();
      this.labels = new org.aswing.util.HashMap();
      this.tipListeners = new org.aswing.util.HashMap();
   }
   static function createInstance(c)
   {
      if(toolTipUI == null)
      {
         toolTipUI = new org.aswing.plaf.basic.BasicToolTipUI();
      }
      return toolTipUI;
   }
   function installUI(c)
   {
      var _loc2_ = org.aswing.JToolTip(c);
      this.installDefaults(_loc2_);
      this.initallComponents(_loc2_);
      this.installListeners(_loc2_);
   }
   function installDefaults(b)
   {
      var _loc1_ = "ToolTip.";
      org.aswing.LookAndFeel.installColorsAndFont(b,_loc1_ + "background",_loc1_ + "foreground",_loc1_ + "font");
      org.aswing.LookAndFeel.installBorder(b,_loc1_ + "border");
      org.aswing.LookAndFeel.installBasicProperties(b,_loc1_);
   }
   function getLabel(c)
   {
      return org.aswing.JLabel(this.labels["get"](c.getID()));
   }
   function initallComponents(b)
   {
      b.setLayout(new org.aswing.BorderLayout());
      var _loc2_ = new org.aswing.JLabel(b.getTipText());
      _loc2_.setTriggerEnabled(false);
      _loc2_.setFont(null);
      b.append(_loc2_,org.aswing.BorderLayout.CENTER);
      this.labels.put(b.getID(),_loc2_);
   }
   function installListeners(b)
   {
      var _loc2_ = b.addEventListener(org.aswing.JToolTip.ON_TIP_TEXT_CHANGED,this.__tipTextChanged,this);
      this.tipListeners.put(b.getID(),_loc2_);
   }
   function __tipTextChanged(toolTip)
   {
      this.getLabel(toolTip).setText(toolTip.getTipText());
   }
   function uninstallUI(c)
   {
      var _loc2_ = org.aswing.JToolTip(c);
      this.uninstallDefaults(_loc2_);
      this.uninstallListeners(_loc2_);
      this.uninstallComponents(_loc2_);
   }
   function uninstallDefaults(b)
   {
      org.aswing.LookAndFeel.uninstallBorder(b);
   }
   function uninstallComponents(b)
   {
      var _loc2_ = org.aswing.JLabel(this.labels.remove(b.getID()));
      b.remove(_loc2_);
   }
   function uninstallListeners(b)
   {
      b.removeEventListener(this.tipListeners.remove(b.getID()));
   }
}
